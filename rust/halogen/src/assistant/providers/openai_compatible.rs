use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;

use laravel::http::client::{self, ServerSentEvent};
use serde_json::{Map, Value, json};

use super::{Reader, arguments, json, said, tokens};
use crate::assistant::provider::{
    FinishReason, Message, ProviderError, Role, StepEvent, StepRequest, StepResponse, StepStream, TextProvider,
    ToolCall, ToolDefinition, Usage,
};

const WIRE: &str = "the OpenAI-compatible endpoint";

/// An endpoint that speaks OpenAI's Chat Completions, as Groq, Mistral, DeepSeek, Gemini, OpenRouter,
/// vLLM and Ollama do. `AI_PROVIDER=ollama` reads `OLLAMA_URL`, `OLLAMA_MODEL` and `OLLAMA_API_KEY`.
///
/// ```ignore
/// OpenAiCompatible::new("https://api.groq.com/openai/v1").api_key(key).default_model("openai/gpt-oss-120b")
/// ```
#[derive(Clone)]
pub struct OpenAiCompatible {
    base_url: String,
    api_key: Option<String>,
    default_model: Option<String>,
}

impl OpenAiCompatible {
    /// The endpoint at `base_url`, such as `http://localhost:11434/v1`, which takes no key unless
    /// [`api_key`](Self::api_key) sets one, and has no default model.
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: None,
            default_model: None,
        }
    }

    /// The key that it sends as a bearer token.
    #[must_use]
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// The model of a request that names none. Without one, such a request fails.
    #[must_use]
    pub fn default_model(mut self, model: impl Into<String>) -> Self {
        self.default_model = Some(model.into());
        self
    }

    fn body(&self, model: &str, request: &StepRequest) -> Value {
        let mut messages = Vec::new();
        if let Some(instructions) = request.instructions.as_deref().filter(|text| !text.is_empty()) {
            messages.push(json!({ "role": "system", "content": instructions }));
        }
        for message in &request.messages {
            chat_messages(message, &mut messages);
        }
        let mut body = Map::new();
        body.insert("model".into(), json!(model));
        body.insert("stream".into(), json!(true));
        body.insert("stream_options".into(), json!({ "include_usage": true }));
        if let Some(max_tokens) = request.max_tokens {
            body.insert("max_tokens".into(), json!(max_tokens));
        }
        body.insert("messages".into(), Value::Array(messages));
        if !request.tools.is_empty() {
            body.insert("tools".into(), request.tools.iter().map(tool).collect());
        }
        Value::Object(body)
    }
}

impl fmt::Debug for OpenAiCompatible {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenAiCompatible")
            .field("base_url", &self.base_url)
            .field("default_model", &self.default_model)
            .finish_non_exhaustive()
    }
}

impl TextProvider for OpenAiCompatible {
    fn stream_step(&self, request: &StepRequest) -> impl Future<Output = laravel::Result<StepStream>> + Send {
        let key = self.api_key.clone().filter(|key| !key.is_empty());
        let model = request.model.clone().or_else(|| self.default_model.clone());
        let body = model.as_deref().map(|model| self.body(model, request));
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        async move {
            let Some(body) = body else {
                let problem = format!("{WIRE} at {url} has no default model, and the request names none");
                return Err(ProviderError::new(None, problem).into());
            };
            let mut request = client::post(url).json(body);
            if let Some(key) = &key {
                request = request.token(key);
            }
            super::stream_step(WIRE, key, request, Completions::default()).await
        }
    }
}

fn chat_messages(message: &Message, messages: &mut Vec<Value>) {
    match message.role {
        Role::User => messages.push(json!({ "role": "user", "content": message.text() })),
        Role::Assistant => {
            let mut said = Map::new();
            said.insert("role".into(), json!("assistant"));
            let text = message.text();
            if !text.is_empty() {
                said.insert("content".into(), json!(text));
            }
            let calls: Vec<Value> = message
                .tool_calls()
                .map(|call| {
                    json!({
                        "id": call.id,
                        "type": "function",
                        "function": { "name": call.name, "arguments": call.arguments.to_string() },
                    })
                })
                .collect();
            if !calls.is_empty() {
                said.insert("tool_calls".into(), Value::Array(calls));
            }
            messages.push(Value::Object(said));
        }
        Role::Tool => messages.extend(
            message
                .tool_results()
                .map(|result| json!({ "role": "tool", "tool_call_id": result.id, "content": result.output })),
        ),
    }
}

fn tool(tool: &ToolDefinition) -> Value {
    let ToolDefinition::Function {
        name,
        description,
        parameters,
    } = tool;
    json!({ "type": "function", "function": { "name": name, "description": description, "parameters": parameters } })
}

// A stream of Chat Completions' chunks, which ends with `data: [DONE]`.
#[derive(Default)]
struct Completions {
    // By index: the call's ID, the tool's name and the arguments so far.
    calls: BTreeMap<u64, (String, String, String)>,
    reason: Option<String>,
    is_refusal: bool,
    response: StepResponse,
    is_done: bool,
}

impl Completions {
    // A step's calls are whole once its finish reason, or its end, arrives.
    fn calls(&mut self) -> Result<Vec<StepEvent>, String> {
        let mut events = Vec::new();
        for (id, name, streamed) in std::mem::take(&mut self.calls).into_values() {
            let call = ToolCall {
                id,
                name,
                arguments: arguments(&streamed)?,
            };
            self.response.tool_calls.push(call.clone());
            events.push(StepEvent::ToolCall(call));
        }
        Ok(events)
    }
}

impl Reader for Completions {
    fn read(&mut self, event: &ServerSentEvent) -> Result<Vec<StepEvent>, String> {
        let mut events = Vec::new();
        if event.data().trim() == "[DONE]" {
            events.extend(self.calls()?);
            self.response.finish_reason = if !self.response.tool_calls.is_empty() {
                FinishReason::ToolCalls
            } else if self.is_refusal {
                FinishReason::ContentFilter
            } else {
                match self.reason.as_deref() {
                    Some("stop") => FinishReason::Stop,
                    Some("length") => FinishReason::Length,
                    Some("content_filter") => FinishReason::ContentFilter,
                    _ => FinishReason::Unknown,
                }
            };
            self.is_done = true;
            events.push(StepEvent::Finish(std::mem::take(&mut self.response)));
            return Ok(events);
        }
        let chunk = json(event)?;
        if chunk.get("error").is_some() {
            return Err(said(&chunk).unwrap_or_default());
        }
        let text = |value: Option<&Value>| value.and_then(Value::as_str).unwrap_or_default().to_owned();
        if let Some(choice) = chunk.pointer("/choices/0") {
            let delta = &choice["delta"];
            for (kind, is_refusal) in [("content", false), ("refusal", true)] {
                let delta = text(delta.get(kind));
                if !delta.is_empty() {
                    self.is_refusal |= is_refusal;
                    self.response.text.push_str(&delta);
                    events.push(StepEvent::TextDelta { delta });
                }
            }
            for call in delta.get("tool_calls").and_then(Value::as_array).into_iter().flatten() {
                let (id, name, streamed) = self
                    .calls
                    .entry(call["index"].as_u64().unwrap_or_default())
                    .or_default();
                if let Some(started) = call.get("id").and_then(Value::as_str) {
                    *id = started.to_owned();
                }
                if let Some(called) = call.pointer("/function/name").and_then(Value::as_str) {
                    *name = called.to_owned();
                }
                streamed.push_str(&text(call.pointer("/function/arguments")));
            }
            if let Some(reason) = choice.get("finish_reason").and_then(Value::as_str) {
                self.reason = Some(reason.to_owned());
                events.extend(self.calls()?);
            }
        }
        if let Some(usage) = chunk.get("usage").filter(|usage| usage.is_object()) {
            self.response.usage = Usage {
                input_tokens: usage["prompt_tokens"].as_u64().unwrap_or_default(),
                output_tokens: usage["completion_tokens"].as_u64().unwrap_or_default(),
                cache_read_input_tokens: tokens(usage.pointer("/prompt_tokens_details/cached_tokens")),
                cache_write_input_tokens: None,
                reasoning_tokens: tokens(usage.pointer("/completion_tokens_details/reasoning_tokens")),
            };
            if self.response.usage != Usage::default() {
                events.push(StepEvent::Usage(self.response.usage));
            }
        }
        Ok(events)
    }

    fn is_done(&self) -> bool {
        self.is_done
    }
}
