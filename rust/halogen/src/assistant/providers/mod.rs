//! The three wires that a [`TextProvider`](super::TextProvider) speaks: Anthropic's Messages API,
//! OpenAI's Responses API, and Chat Completions, which the compatible endpoints share. Each goes
//! through the framework's HTTP client, whose fakes see every request.

mod anthropic;
mod openai;
mod openai_compatible;
#[cfg(test)]
mod tests;

use laravel::http::client::{self, Backoff, PendingRequest, ServerSentEvent};
use laravel::stream::{StreamExt, try_stream};
use laravel::time::ToSpan;
use serde_json::Value;

pub use self::anthropic::Anthropic;
pub use self::openai::OpenAi;
pub use self::openai_compatible::OpenAiCompatible;
use super::provider::{ProviderError, StepEvent, StepStream};

// A request is sent three times at most, and never again once an event has arrived.
const ATTEMPTS: u32 = 3;

// A model may think for minutes before its first event.
const IDLE_MINUTES: i64 = 5;

/// What a wire makes of each event of its stream.
trait Reader: Send + 'static {
    /// The step's events that `event` gives, or the provider's own words when it reports a failure.
    fn read(&mut self, event: &ServerSentEvent) -> Result<Vec<StepEvent>, String>;

    /// Whether the stream reached its end.
    fn is_done(&self) -> bool;
}

/// Sends `request` as `wire`, again after a 429, a 5xx or a lost connection, and streams what
/// `reader` makes of its events. `key` never shows in an error.
async fn stream_step(
    wire: &'static str,
    key: Option<String>,
    request: PendingRequest,
    mut reader: impl Reader,
) -> laravel::Result<StepStream> {
    let response = request
        .timeout(IDLE_MINUTES.minutes())
        .retry(ATTEMPTS, Backoff::exponential(500.milliseconds()))
        .retry_when(|error, _| is_transient(error))
        .stream()
        .await
        .map_err(|error| refused(wire, key.as_deref(), &error))?;
    let mut events = response.events();
    Ok(Box::pin(try_stream! {
        while !reader.is_done() {
            let Some(event) = events.next().await else {
                Err::<(), _>(ProviderError::new(None, format!("{wire}'s stream ended before the step did")))?;
                break;
            };
            let event = event.map_err(|error| {
                ProviderError::new(None, redacted(&format!("{wire}'s stream broke: {error}"), key.as_deref()))
            })?;
            let read = reader.read(&event).map_err(|said| {
                ProviderError::new(None, redacted(&format!("{wire}'s stream failed: {said}"), key.as_deref()))
            })?;
            for event in read {
                yield event;
            }
        }
    }))
}

fn is_transient(error: &client::Error) -> bool {
    match error {
        client::Error::Connection(_) => true,
        _ => error
            .response()
            .is_some_and(|response| response.status() == 429 || response.status().is_server_error()),
    }
}

// The provider's own message, which the log gets, as a refusal's JSON body holds it.
fn refused(wire: &str, key: Option<&str>, error: &client::Error) -> laravel::Error {
    let failure = match error.response() {
        Some(response) => {
            let status = response.status().as_u16();
            let said = response
                .json::<Value>()
                .ok()
                .and_then(|body| said(&body))
                .unwrap_or_else(|| response.text().into_owned());
            ProviderError::new(Some(status), format!("{wire} answered {status}: {said}"))
        }
        None => ProviderError::new(None, format!("{wire} couldn't be reached: {error}")),
    };
    let message = redacted(&failure.to_string(), key);
    ProviderError::new(failure.status, message).into()
}

/// The message of a provider's error object, as each wire writes it: `{"error": {"message": ..}}`.
fn said(body: &Value) -> Option<String> {
    body.pointer("/error/message")
        .or_else(|| body.get("message"))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn redacted(text: &str, key: Option<&str>) -> String {
    match key.filter(|key| !key.is_empty()) {
        Some(key) => text.replace(key, "[redacted]"),
        None => text.to_owned(),
    }
}

/// A count of tokens, `None` for zero.
fn tokens(value: Option<&Value>) -> Option<u64> {
    value.and_then(Value::as_u64).filter(|count| *count > 0)
}

/// The JSON of an event's data, which a wire's stream always writes.
fn json(event: &ServerSentEvent) -> Result<Value, String> {
    event
        .json()
        .map_err(|_| format!("an event isn't JSON: {}", event.data()))
}

/// The arguments of a tool call, from the text that a stream wrote them in.
fn arguments(text: &str) -> Result<Value, String> {
    if text.trim().is_empty() {
        return Ok(Value::Object(serde_json::Map::new()));
    }
    serde_json::from_str(text).map_err(|_| format!("a tool call's arguments aren't JSON: {text}"))
}
