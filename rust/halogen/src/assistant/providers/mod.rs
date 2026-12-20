//! One step of the model through Laravel's AI SDK. The panel's tools go to it as client tools, whose calls end its
//! loop after the step, so that the run makes each call itself.

#[cfg(test)]
mod tests;

use std::any::Any;
use std::fmt;
use std::future::Future;
use std::time::Duration;

use laravel::ai::{
    self, AnonymousAgent, Event, IntoProvider, Overloaded, PendingPrompt, ProviderOptions, ProviderTarget, RateLimited,
};
use laravel::config::ai::{Anthropic, OpenAi, OpenAiCompatible};
use laravel::http::client;
use laravel::stream::{StreamExt, try_stream};
use laravel::task;
use serde_json::{Map, Value, json};

use super::Settings;
use super::provider::{
    ContentPart, FinishReason, Message, ReplayBlock, Role, StepEvent, StepRequest, StepResponse, StepStream, ToolCall,
    ToolDefinition, Usage,
};

// `conformance/assistant/providers/limits.json` holds both implementations to these. Rust holds an event to no size,
// as the SDK reads each whole, from an endpoint that the host chose.
const ATTEMPTS: u32 = 3;
const IDLE_MINUTES: u64 = 5;

/// The provider of a run, with the key that its errors never show where Halogen knows it: that of the SDK's settings
/// that a host named in code, and the environment's.
#[derive(Clone)]
pub(crate) struct Provider {
    target: ProviderTarget,
    key: Option<String>,
}

impl Provider {
    pub(crate) fn new<P: IntoProvider + 'static>(provider: P) -> Self {
        let named = &provider as &dyn Any;
        let key = named
            .downcast_ref::<Anthropic>()
            .and_then(|settings| settings.api_key.clone())
            .or_else(|| {
                named
                    .downcast_ref::<OpenAi>()
                    .and_then(|settings| settings.api_key.clone())
            })
            .or_else(|| {
                named
                    .downcast_ref::<OpenAiCompatible>()
                    .and_then(|settings| settings.api_key.clone())
            });
        Self {
            target: provider.into_provider(),
            key,
        }
    }

    // Each key that an error might quote: the provider's own, and those of the environment, which a target that the
    // host built from them doesn't show. An application without the section, as a unit test, has none of the latter.
    fn keys(&self) -> Vec<String> {
        let config = laravel::config();
        let environment = config.get::<Settings>().into_iter().flat_map(|settings| {
            [
                settings.anthropic_api_key.clone(),
                settings.openai_api_key.clone(),
                settings.ollama_api_key.clone(),
            ]
        });
        std::iter::once(self.key.clone())
            .chain(environment)
            .flatten()
            .filter(|key| !key.trim().is_empty())
            .collect()
    }
}

/// Streams one step of `request` from `provider`. A refusal before the model's first event is asked again, twice at
/// most, after a 429, a 5xx or a lost connection, and a stream that sends nothing for five minutes fails. An error never
/// shows a key that the provider echoed. `waits` hears of each wait before a request is asked again.
pub(crate) async fn stream_step(
    provider: &Provider,
    request: &StepRequest,
    waits: &(dyn Fn(Duration) + Sync),
) -> laravel::Result<StepStream> {
    let keys = provider.keys();
    let mut events = streamed(&provider.target, request, waits)
        .await
        .map_err(|error| redacted(error, &keys))?;
    Ok(Box::pin(try_stream! {
        while let Some(event) = events.next().await {
            yield event.map_err(|error| redacted(error, &keys))?;
        }
    }))
}

/// A provider's failure whose words quoted a key, with the key replaced.
#[derive(Debug)]
struct Redacted {
    statuses: Vec<u16>,
    message: String,
}

impl fmt::Display for Redacted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Redacted {}

fn redacted(error: laravel::Error, keys: &[String]) -> laravel::Error {
    let (shown, debug) = (error.to_string(), format!("{error:?}"));
    if !keys
        .iter()
        .any(|key| shown.contains(key.as_str()) || debug.contains(key.as_str()))
    {
        return error;
    }
    let message = keys
        .iter()
        .fold(shown, |message, key| message.replace(key.as_str(), "[redacted]"));
    Redacted {
        statuses: statuses(&error),
        message,
    }
    .into()
}

async fn streamed(
    provider: &ProviderTarget,
    request: &StepRequest,
    waits: &(dyn Fn(Duration) + Sync),
) -> laravel::Result<StepStream> {
    let mut attempt = 1;
    loop {
        let mut events = Box::pin(prompt(provider, request).stream());
        let first = loop {
            match quiet(events.next()).await? {
                Some(Ok(event)) => {
                    let read = read(event);
                    if !read.is_empty() {
                        break Ok(read);
                    }
                }
                Some(Err(error)) => break Err(error),
                None => break Err(ended()),
            }
        };
        let error = match first {
            Ok(first) => {
                return Ok(Box::pin(try_stream! {
                    let mut next = first;
                    loop {
                        let mut finished = false;
                        for event in next {
                            finished |= matches!(event, StepEvent::Finish(_));
                            yield event;
                        }
                        if finished {
                            break;
                        }
                        next = match quiet(events.next()).await? {
                            Some(event) => read(event?),
                            None => Err::<Vec<StepEvent>, _>(ended())?,
                        };
                    }
                }));
            }
            Err(error) => error,
        };
        match transient(&error) {
            Some(wait) if attempt < ATTEMPTS => {
                let wait = wait.unwrap_or_else(|| Duration::from_millis(500) * 2u32.pow(attempt - 1));
                waits(wait);
                task::sleep(wait).await;
                attempt += 1;
            }
            _ => return Err(error),
        }
    }
}

/// The HTTP statuses that `error`, a provider's refusal, may have had, as far as the SDK keeps them.
pub(crate) fn statuses(error: &laravel::Error) -> Vec<u16> {
    if let Some(redacted) = error.downcast_ref::<Redacted>() {
        redacted.statuses.clone()
    } else if error.is::<RateLimited>() {
        vec![429]
    } else if error.is::<Overloaded>() {
        vec![503, 529]
    } else {
        error
            .downcast_ref::<ai::ProviderError>()
            .and_then(|refused| refused.status)
            .into_iter()
            .collect()
    }
}

// One step, which the SDK's loop ends after the model's first answer, whether it calls a tool or not. The Responses
// API keeps nothing and gives its reasoning back for the next step, and Anthropic caches the conversation too.
fn prompt(provider: &ProviderTarget, request: &StepRequest) -> PendingPrompt<AnonymousAgent<String>> {
    let options = ProviderOptions::new()
        .set("openai", "store", json!(false))
        .set("openai", "include", json!(["reasoning.encrypted_content"]))
        .set("anthropic", "cache_control", json!({ "type": "ephemeral" }));
    let mut prompt = ai::agent(request.instructions.clone().unwrap_or_default())
        .provider(provider.clone())
        .messages(request.messages.iter().map(message).collect())
        .max_steps(1)
        .cache_instructions(true)
        .provider_options(options);
    for ToolDefinition::Function {
        name,
        description,
        parameters,
    } in &request.tools
    {
        prompt = prompt.tool(ai::Tool::client(name, description, parameters.clone()));
    }
    if let Some(model) = &request.model {
        prompt = prompt.model(model.as_str());
    }
    if let Some(tokens) = request.max_tokens {
        prompt = prompt.max_tokens(tokens);
    }
    prompt
}

fn message(message: &Message) -> ai::Message {
    ai::Message {
        role: match message.role {
            Role::User => ai::Role::User,
            Role::Assistant => ai::Role::Assistant,
            Role::Tool => ai::Role::Tool,
        },
        content: message.content.iter().map(part).collect(),
        replay_blocks: message
            .replay_blocks
            .iter()
            .map(|block| ai::ReplayBlock::new(block.data.clone()))
            .collect(),
        replay_provider: None,
    }
}

fn part(part: &ContentPart) -> ai::ContentPart {
    match part {
        ContentPart::Text { text } => ai::ContentPart::Text { text: text.clone() },
        ContentPart::ToolCall(call) => ai::ContentPart::ToolCall(ai::ToolCall {
            id: call.id.clone(),
            name: call.name.clone(),
            arguments: call.arguments.clone(),
            result_id: None,
        }),
        ContentPart::ToolResult(result) => ai::ContentPart::ToolResult(ai::ToolResult {
            id: result.id.clone(),
            name: result.name.clone(),
            arguments: Value::Object(Map::new()),
            output: ai::ToolOutput::Text(result.output.clone()),
            result_id: None,
            failed: result.failed,
            denied: result.denied,
        }),
    }
}

// What the step writes of an event of the SDK's stream: its text as it comes, each call once whole, and the step's end.
fn read(event: Event<String>) -> Vec<StepEvent> {
    match event {
        Event::TextDelta { delta, .. } => vec![StepEvent::TextDelta { delta }],
        Event::ToolCall(call) => vec![StepEvent::ToolCall(ToolCall {
            id: call.id,
            name: call.name,
            arguments: call.arguments,
        })],
        Event::StepFinish(step) => vec![StepEvent::Finish(StepResponse {
            text: step.text,
            tool_calls: step
                .tool_calls
                .into_iter()
                .map(|call| ToolCall {
                    id: call.id,
                    name: call.name,
                    arguments: call.arguments,
                })
                .collect(),
            finish_reason: match step.finish_reason {
                ai::FinishReason::Stop => FinishReason::Stop,
                ai::FinishReason::ToolCalls => FinishReason::ToolCalls,
                ai::FinishReason::Length => FinishReason::Length,
                ai::FinishReason::ContentFilter => FinishReason::ContentFilter,
                _ => FinishReason::Unknown,
            },
            usage: usage(&step.usage),
            replay_blocks: step
                .replay_blocks
                .into_iter()
                .map(|block| ReplayBlock::new(block.data))
                .collect(),
        })],
        _ => Vec::new(),
    }
}

fn usage(usage: &ai::Usage) -> Usage {
    let counted = |count: Option<u64>| count.filter(|count| *count > 0);
    Usage {
        input_tokens: usage.input_tokens,
        output_tokens: usage.output_tokens,
        cache_read_input_tokens: counted(usage.cache_read_input_tokens),
        cache_write_input_tokens: counted(usage.cache_write_input_tokens),
        reasoning_tokens: counted(usage.reasoning_tokens),
    }
}

// The wait before a refusal is asked again: `Some` for a 429, a 5xx or a lost connection, with the provider's
// `Retry-After` when it gave one.
fn transient(error: &laravel::Error) -> Option<Option<Duration>> {
    if let Some(limited) = error.downcast_ref::<RateLimited>() {
        return Some(limited.retry_after().map(Duration::from));
    }
    if let Some(overloaded) = error.downcast_ref::<Overloaded>() {
        return Some(overloaded.retry_after().map(Duration::from));
    }
    let server = error
        .downcast_ref::<ai::ProviderError>()
        .is_some_and(|refused| refused.status.is_some_and(|status| status >= 500));
    let lost = error
        .downcast_ref::<client::Error>()
        .is_some_and(|failed| matches!(failed, client::Error::Connection(_)));
    (server || lost).then_some(None)
}

async fn quiet<T>(next: impl Future<Output = T>) -> laravel::Result<T> {
    task::timeout(Duration::from_secs(IDLE_MINUTES * 60), next)
        .await
        .map_err(|_| laravel::Error::msg(format!("the provider sent nothing for {IDLE_MINUTES} minutes")))
}

fn ended() -> laravel::Error {
    laravel::Error::msg("the provider's answer ended before the step did")
}
