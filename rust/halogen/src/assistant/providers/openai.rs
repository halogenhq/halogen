use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;

use laravel::http::client;
use serde_json::{Map, Value, json};

use super::{Reader, arguments, json, said, tokens};
use crate::assistant::provider::{
    ContentPart, FinishReason, Message, ProviderError, ReplayBlock, Role, StepEvent, StepRequest, StepResponse,
    StepStream, TextProvider, ToolCall, ToolDefinition, Usage,
};

const WIRE: &str = "OpenAI";

/// OpenAI's Responses API, which `AI_PROVIDER=openai` reads from `OPENAI_API_KEY`, `OPENAI_MODEL` and
/// `OPENAI_BASE_URL`. Nothing is stored at OpenAI (`store: false`): a step's reasoning items go back
/// within its run, and the instructions are the first developer message, where the prompt cache
/// reaches them.
#[derive(Clone)]
pub struct OpenAi {
    api_key: Option<String>,
    base_url: String,
    default_model: String,
}

impl Default for OpenAi {
    fn default() -> Self {
        Self {
            api_key: None,
            base_url: "https://api.openai.com/v1".to_owned(),
            default_model: "gpt-6.2-sol".to_owned(),
        }
    }
}

impl OpenAi {
    /// OpenAI's API with `api_key`, such as a tenant's own.
    pub fn with_api_key(api_key: impl Into<String>) -> Self {
        Self::default().api_key(api_key)
    }

    /// The key that it sends as a bearer token.
    #[must_use]
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// The API's URL in place of `https://api.openai.com/v1`, such as a gateway's.
    #[must_use]
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// The model of a request that names none, in place of `gpt-6.2-sol`.
    #[must_use]
    pub fn default_model(mut self, model: impl Into<String>) -> Self {
        self.default_model = model.into();
        self
    }

    fn body(&self, request: &StepRequest) -> Value {
        let mut input = Vec::new();
        if let Some(instructions) = request.instructions.as_deref().filter(|text| !text.is_empty()) {
            input.push(json!({ "role": "developer", "content": [{ "type": "input_text", "text": instructions }] }));
        }
        for message in &request.messages {
            items(message, &mut input);
        }
        let mut body = Map::new();
        body.insert(
            "model".into(),
            json!(request.model.as_deref().unwrap_or(&self.default_model)),
        );
        body.insert("store".into(), json!(false));
        body.insert("stream".into(), json!(true));
        if let Some(max_tokens) = request.max_tokens {
            body.insert("max_output_tokens".into(), json!(max_tokens));
        }
        body.insert("input".into(), Value::Array(input));
        if !request.tools.is_empty() {
            body.insert("tools".into(), request.tools.iter().map(tool).collect());
        }
        Value::Object(body)
    }
}

impl fmt::Debug for OpenAi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenAi")
            .field("base_url", &self.base_url)
            .field("default_model", &self.default_model)
            .finish_non_exhaustive()
    }
}

impl TextProvider for OpenAi {
    fn stream_step(&self, request: &StepRequest) -> impl Future<Output = laravel::Result<StepStream>> + Send {
        let key = self.api_key.clone().filter(|key| !key.is_empty());
        let body = self.body(request);
        let url = format!("{}/responses", self.base_url.trim_end_matches('/'));
        async move {
            let Some(key) = key else {
                return Err(ProviderError::new(None, format!("{WIRE} has no API key: set OPENAI_API_KEY")).into());
            };
            let request = client::post(url).token(&key).json(body);
            super::stream_step(WIRE, Some(key), request, Responses::default()).await
        }
    }
}

// A step's own items go back as they came, its reasoning before its function calls.
fn items(message: &Message, input: &mut Vec<Value>) {
    let texts = |kind: &str| -> Vec<Value> {
        message
            .content
            .iter()
            .filter_map(|part| match part {
                ContentPart::Text { text } if !text.is_empty() => Some(json!({ "type": kind, "text": text })),
                _ => None,
            })
            .collect()
    };
    match message.role {
        Role::User => input.push(json!({ "role": "user", "content": texts("input_text") })),
        Role::Assistant => {
            input.extend(message.replay_blocks.iter().map(|block| block.data.clone()));
            let texts = texts("output_text");
            if !texts.is_empty() {
                input.push(json!({ "role": "assistant", "content": texts }));
            }
            input.extend(message.tool_calls().map(|call| {
                json!({
                    "type": "function_call",
                    "call_id": call.id,
                    "name": call.name,
                    "arguments": call.arguments.to_string(),
                })
            }));
        }
        Role::Tool => input.extend(
            message
                .tool_results()
                .map(|result| json!({ "type": "function_call_output", "call_id": result.id, "output": result.output })),
        ),
    }
}

// The server checks every argument, so no schema is strict, which OpenAI would otherwise try.
fn tool(tool: &ToolDefinition) -> Value {
    let ToolDefinition::Function {
        name,
        description,
        parameters,
    } = tool;
    json!({ "type": "function", "name": name, "description": description, "parameters": parameters, "strict": false })
}

// A stream of the Responses API: https://developers.openai.com/api/docs/guides/streaming-responses.
#[derive(Default)]
struct Responses {
    // By item ID: the call's ID, the tool's name and the arguments so far.
    calls: BTreeMap<String, (String, String, String)>,
    is_refusal: bool,
    response: StepResponse,
    is_done: bool,
}

impl Reader for Responses {
    fn read(&mut self, data: &str) -> Result<Vec<StepEvent>, String> {
        let event = json(data)?;
        let text = |value: Option<&Value>| value.and_then(Value::as_str).unwrap_or_default().to_owned();
        let mut events = Vec::new();
        match event.get("type").and_then(Value::as_str).unwrap_or_default() {
            "response.output_text.delta" | "response.refusal.delta" => {
                self.is_refusal |= event["type"] == "response.refusal.delta";
                let delta = text(event.get("delta"));
                self.response.text.push_str(&delta);
                events.push(StepEvent::TextDelta { delta });
            }
            "response.output_item.added" if event["item"]["type"] == "function_call" => {
                let item = &event["item"];
                let call = (text(item.get("call_id")), text(item.get("name")), String::new());
                self.calls.insert(text(item.get("id")), call);
            }
            "response.function_call_arguments.delta" => {
                if let Some((_, _, arguments)) = self.calls.get_mut(&text(event.get("item_id"))) {
                    arguments.push_str(&text(event.get("delta")));
                }
            }
            "response.output_item.done" => {
                let item = &event["item"];
                match item.get("type").and_then(Value::as_str).unwrap_or_default() {
                    "function_call" => {
                        let (id, name, streamed) = self.calls.remove(&text(item.get("id"))).unwrap_or_default();
                        let call = ToolCall {
                            id: item.get("call_id").and_then(Value::as_str).map_or(id, str::to_owned),
                            name: item.get("name").and_then(Value::as_str).map_or(name, str::to_owned),
                            arguments: arguments(
                                item.get("arguments")
                                    .and_then(Value::as_str)
                                    .filter(|done| !done.is_empty())
                                    .unwrap_or(&streamed),
                            ),
                        };
                        self.response.tool_calls.push(call.clone());
                        events.push(StepEvent::ToolCall(call));
                    }
                    "reasoning" => self.response.replay_blocks.push(ReplayBlock::new(item.clone())),
                    _ => {}
                }
            }
            "response.completed" | "response.incomplete" => {
                let response = &event["response"];
                let usage = &response["usage"];
                self.response.usage = Usage {
                    input_tokens: usage["input_tokens"].as_u64().unwrap_or_default(),
                    output_tokens: usage["output_tokens"].as_u64().unwrap_or_default(),
                    cache_read_input_tokens: tokens(usage.pointer("/input_tokens_details/cached_tokens")),
                    cache_write_input_tokens: None,
                    reasoning_tokens: tokens(usage.pointer("/output_tokens_details/reasoning_tokens")),
                };
                if self.response.usage != Usage::default() {
                    events.push(StepEvent::Usage(self.response.usage));
                }
                self.response.finish_reason = if !self.response.tool_calls.is_empty() {
                    FinishReason::ToolCalls
                } else if self.is_refusal {
                    FinishReason::ContentFilter
                } else {
                    match (
                        response["status"].as_str(),
                        response.pointer("/incomplete_details/reason"),
                    ) {
                        (Some("completed"), _) => FinishReason::Stop,
                        (_, Some(reason)) if reason == "max_output_tokens" => FinishReason::Length,
                        (_, Some(reason)) if reason == "content_filter" => FinishReason::ContentFilter,
                        _ => FinishReason::Unknown,
                    }
                };
                self.is_done = true;
                events.push(StepEvent::Finish(std::mem::take(&mut self.response)));
            }
            "response.failed" => return Err(said(&event["response"]).unwrap_or_default()),
            "error" => return Err(said(&event).unwrap_or_default()),
            _ => {}
        }
        Ok(events)
    }

    fn is_done(&self) -> bool {
        self.is_done
    }
}
