use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;

use laravel::http::client::{self, ServerSentEvent};
use serde_json::{Map, Value, json};

use super::{Reader, arguments, json, tokens};
use crate::assistant::provider::{
    ContentPart, FinishReason, ProviderError, ReplayBlock, Role, StepEvent, StepRequest, StepResponse, StepStream,
    TextProvider, ToolCall, ToolDefinition, Usage,
};

const WIRE: &str = "Anthropic";

// The newest version, which Anthropic recommends: https://platform.claude.com/docs/en/api/versioning.
const VERSION: &str = "2026-10-21";

// The Messages API requires a limit, and Anthropic's guidance gives this one for a streamed request.
const MAX_TOKENS: u32 = 64_000;

/// Anthropic's Messages API, which `AI_PROVIDER=anthropic` reads from `ANTHROPIC_API_KEY`,
/// `ANTHROPIC_MODEL` and `ANTHROPIC_BASE_URL`. The instructions and the request carry
/// `cache_control`, and a step's thinking blocks go back unchanged within its run.
#[derive(Clone)]
pub struct Anthropic {
    api_key: Option<String>,
    base_url: String,
    default_model: String,
}

impl Default for Anthropic {
    fn default() -> Self {
        Self {
            api_key: None,
            base_url: "https://api.anthropic.com/v1".to_owned(),
            default_model: "claude-sonnet-5-5".to_owned(),
        }
    }
}

impl Anthropic {
    /// Anthropic's API with `api_key`, such as a tenant's own.
    pub fn with_api_key(api_key: impl Into<String>) -> Self {
        Self::default().api_key(api_key)
    }

    /// The key that it sends as a bearer token, as Anthropic's SDKs do from API version `2026-10-21`.
    #[must_use]
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// The API's URL in place of `https://api.anthropic.com/v1`, such as a gateway's.
    #[must_use]
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// The model of a request that names none, in place of `claude-sonnet-5-5`.
    #[must_use]
    pub fn default_model(mut self, model: impl Into<String>) -> Self {
        self.default_model = model.into();
        self
    }

    fn body(&self, request: &StepRequest) -> Value {
        let mut body = Map::new();
        body.insert(
            "model".into(),
            json!(request.model.as_deref().unwrap_or(&self.default_model)),
        );
        body.insert("max_tokens".into(), json!(request.max_tokens.unwrap_or(MAX_TOKENS)));
        body.insert("stream".into(), json!(true));
        body.insert("cache_control".into(), json!({ "type": "ephemeral" }));
        if let Some(instructions) = request.instructions.as_deref().filter(|text| !text.is_empty()) {
            body.insert(
                "system".into(),
                json!([{ "type": "text", "text": instructions, "cache_control": { "type": "ephemeral" } }]),
            );
        }
        body.insert("messages".into(), request.messages.iter().map(message).collect());
        if !request.tools.is_empty() {
            body.insert("tools".into(), request.tools.iter().map(tool).collect());
        }
        Value::Object(body)
    }
}

impl fmt::Debug for Anthropic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Anthropic")
            .field("base_url", &self.base_url)
            .field("default_model", &self.default_model)
            .finish_non_exhaustive()
    }
}

impl TextProvider for Anthropic {
    fn stream_step(&self, request: &StepRequest) -> impl Future<Output = laravel::Result<StepStream>> + Send {
        let key = self.api_key.clone().filter(|key| !key.is_empty());
        let body = self.body(request);
        let url = format!("{}/messages", self.base_url.trim_end_matches('/'));
        async move {
            let Some(key) = key else {
                return Err(ProviderError::new(None, format!("{WIRE} has no API key: set ANTHROPIC_API_KEY")).into());
            };
            let request = client::post(url)
                .token(&key)
                .header("anthropic-version", VERSION)
                .json(body);
            super::stream_step(WIRE, Some(key), request, Messages::default()).await
        }
    }
}

fn message(message: &crate::assistant::provider::Message) -> Value {
    let blocks: Vec<Value> = match message.role {
        Role::User => message
            .content
            .iter()
            .filter_map(|part| match part {
                ContentPart::Text { text } if !text.is_empty() => Some(json!({ "type": "text", "text": text })),
                _ => None,
            })
            .collect(),
        Role::Assistant => message
            .replay_blocks
            .iter()
            .map(|block| block.data.clone())
            .chain(message.content.iter().filter_map(|part| match part {
                ContentPart::Text { text } if !text.is_empty() => Some(json!({ "type": "text", "text": text })),
                ContentPart::ToolCall(call) => Some(json!({
                    "type": "tool_use",
                    "id": call.id,
                    "name": call.name,
                    "input": call.arguments,
                })),
                _ => None,
            }))
            .collect(),
        Role::Tool => message
            .tool_results()
            .map(|result| {
                let mut block = json!({ "type": "tool_result", "tool_use_id": result.id, "content": result.output });
                if result.failed || result.denied {
                    block["is_error"] = json!(true);
                }
                block
            })
            .collect(),
    };
    let role = if message.role == Role::Assistant {
        "assistant"
    } else {
        "user"
    };
    json!({ "role": role, "content": blocks })
}

fn tool(tool: &ToolDefinition) -> Value {
    let ToolDefinition::Function {
        name,
        description,
        parameters,
    } = tool;
    json!({ "name": name, "description": description, "input_schema": parameters })
}

enum Block {
    Text,
    Thinking { thinking: String, signature: String },
    Redacted(Value),
    ToolUse { id: String, name: String, input: String },
    Other,
}

// A stream of the Messages API: https://platform.claude.com/docs/en/build-with-claude/streaming.
#[derive(Default)]
struct Messages {
    blocks: BTreeMap<u64, Block>,
    usage: Map<String, Value>,
    response: StepResponse,
    is_done: bool,
}

impl Messages {
    fn usage(&mut self, counted: Option<&Value>) -> Option<StepEvent> {
        let counted = counted.and_then(Value::as_object)?;
        for (name, count) in counted.iter().filter(|(_, count)| !count.is_null()) {
            self.usage.insert(name.clone(), count.clone());
        }
        let read = |name: &str| self.usage.get(name).and_then(Value::as_u64).unwrap_or(0);
        self.response.usage = Usage {
            input_tokens: read("input_tokens") + read("cache_read_input_tokens") + read("cache_creation_input_tokens"),
            output_tokens: read("output_tokens"),
            cache_read_input_tokens: tokens(self.usage.get("cache_read_input_tokens")),
            cache_write_input_tokens: tokens(self.usage.get("cache_creation_input_tokens")),
            reasoning_tokens: None,
        };
        let usage = self.response.usage;
        (usage != Usage::default()).then_some(StepEvent::Usage(usage))
    }
}

impl Reader for Messages {
    fn read(&mut self, event: &ServerSentEvent) -> Result<Vec<StepEvent>, String> {
        let event = json(event)?;
        let index = event.get("index").and_then(Value::as_u64).unwrap_or_default();
        let text = |value: Option<&Value>| value.and_then(Value::as_str).unwrap_or_default().to_owned();
        let mut events = Vec::new();
        match event.get("type").and_then(Value::as_str).unwrap_or_default() {
            "message_start" => events.extend(self.usage(event.pointer("/message/usage"))),
            "content_block_start" => {
                let block = &event["content_block"];
                let started = match block.get("type").and_then(Value::as_str).unwrap_or_default() {
                    "text" => Block::Text,
                    "thinking" => Block::Thinking {
                        thinking: text(block.get("thinking")),
                        signature: text(block.get("signature")),
                    },
                    "redacted_thinking" => Block::Redacted(block.clone()),
                    "tool_use" => Block::ToolUse {
                        id: text(block.get("id")),
                        name: text(block.get("name")),
                        input: String::new(),
                    },
                    _ => Block::Other,
                };
                self.blocks.insert(index, started);
            }
            "content_block_delta" => {
                let delta = &event["delta"];
                match (self.blocks.get_mut(&index), delta.get("type").and_then(Value::as_str)) {
                    (Some(Block::Text), Some("text_delta")) => {
                        let delta = text(delta.get("text"));
                        self.response.text.push_str(&delta);
                        events.push(StepEvent::TextDelta { delta });
                    }
                    (Some(Block::Thinking { thinking, .. }), Some("thinking_delta")) => {
                        thinking.push_str(&text(delta.get("thinking")));
                    }
                    (Some(Block::Thinking { signature, .. }), Some("signature_delta")) => {
                        signature.push_str(&text(delta.get("signature")));
                    }
                    (Some(Block::ToolUse { input, .. }), Some("input_json_delta")) => {
                        input.push_str(&text(delta.get("partial_json")));
                    }
                    _ => {}
                }
            }
            "content_block_stop" => match self.blocks.remove(&index) {
                Some(Block::Thinking { thinking, signature }) if !signature.is_empty() => {
                    self.response.replay_blocks.push(ReplayBlock::new(json!({
                        "type": "thinking",
                        "thinking": thinking,
                        "signature": signature,
                    })));
                }
                Some(Block::Redacted(block)) => self.response.replay_blocks.push(ReplayBlock::new(block)),
                Some(Block::ToolUse { id, name, input }) => {
                    let call = ToolCall {
                        id,
                        name,
                        arguments: arguments(&input)?,
                    };
                    self.response.tool_calls.push(call.clone());
                    events.push(StepEvent::ToolCall(call));
                }
                _ => {}
            },
            "message_delta" => {
                if let Some(reason) = event.pointer("/delta/stop_reason").and_then(Value::as_str) {
                    self.response.finish_reason = match reason {
                        "end_turn" | "stop_sequence" => FinishReason::Stop,
                        "tool_use" => FinishReason::ToolCalls,
                        "max_tokens" => FinishReason::Length,
                        "refusal" => FinishReason::ContentFilter,
                        _ => FinishReason::Unknown,
                    };
                }
                events.extend(self.usage(event.get("usage")));
            }
            "message_stop" => {
                self.is_done = true;
                events.push(StepEvent::Finish(std::mem::take(&mut self.response)));
            }
            "error" => return Err(text(event.pointer("/error/message"))),
            _ => {}
        }
        Ok(events)
    }

    fn is_done(&self) -> bool {
        self.is_done
    }
}
