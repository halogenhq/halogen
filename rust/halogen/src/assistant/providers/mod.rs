//! The three wires that a [`TextProvider`](super::TextProvider) speaks: Anthropic's Messages API,
//! OpenAI's Responses API, and Chat Completions, which the compatible endpoints share. Each goes
//! through the framework's HTTP client, whose fakes see every request.

mod anthropic;
mod openai;
mod openai_compatible;
#[cfg(test)]
mod tests;

use std::collections::VecDeque;

use laravel::http::client::{self, Backoff, PendingRequest};
use laravel::stream::{StreamExt, try_stream};
use laravel::time::ToSpan;
use serde_json::Value;

pub use self::anthropic::Anthropic;
pub use self::openai::OpenAi;
pub use self::openai_compatible::OpenAiCompatible;
use super::provider::{ProviderError, StepEvent, StepStream};

// `conformance/assistant/providers/limits.json` holds both editions to these.
const ATTEMPTS: u32 = 3;
const IDLE_MINUTES: i64 = 5;
const EVENT_BYTES: usize = 1 << 20;

/// What a wire makes of each event of its stream.
trait Reader: Send + 'static {
    /// The step's events that an event's `data` gives, or the provider's own words when it reports a failure.
    fn read(&mut self, data: &str) -> Result<Vec<StepEvent>, String>;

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
    let mut chunks = response.chunks();
    let mut events = Events::default();
    let failed =
        move |what: String| ProviderError::new(None, redacted(&format!("{wire}'s stream {what}"), key.as_deref()));
    Ok(Box::pin(try_stream! {
        let mut arrived = VecDeque::new();
        while !reader.is_done() {
            let Some(data) = arrived.pop_front() else {
                let Some(chunk) = chunks.next().await else {
                    Err::<(), _>(failed("ended before the step did".to_owned()))?;
                    break;
                };
                let chunk = chunk.map_err(|error| failed(format!("broke: {error}")))?;
                arrived.extend(events.feed(&chunk).map_err(|said| failed(format!("failed: {said}")))?);
                continue;
            };
            for event in reader.read(&data).map_err(|said| failed(format!("failed: {said}")))? {
                yield event;
            }
        }
    }))
}

// The data of each server-sent event, as the framework's `events()` reads it, but with an event held to
// `EVENT_BYTES`, its line breaks included, so that a stream that never ends one can't grow without bound.
#[derive(Default)]
struct Events {
    line: Vec<u8>,
    data: String,
    after_return: bool,
    size: usize,
    started: bool,
}

impl Events {
    fn feed(&mut self, chunk: &[u8]) -> Result<Vec<String>, String> {
        let mut events = Vec::new();
        for &byte in chunk {
            match byte {
                b'\n' if self.after_return => {
                    self.after_return = false;
                    // The `\n` of a `\r\n` belongs to the line that the `\r` ended, if any.
                    if self.size > 0 {
                        self.size += 1;
                    }
                }
                b'\n' | b'\r' => {
                    self.after_return = byte == b'\r';
                    let line = std::mem::take(&mut self.line);
                    if line.is_empty() {
                        self.size = 0;
                        if !self.data.is_empty() {
                            let mut data = std::mem::take(&mut self.data);
                            data.pop();
                            events.push(data);
                        }
                    } else {
                        self.size += 1;
                        self.field(&line);
                    }
                }
                _ => {
                    self.after_return = false;
                    self.size += 1;
                    self.line.push(byte);
                }
            }
            if self.size > EVENT_BYTES {
                return Err(format!("sent an event of more than {EVENT_BYTES} bytes"));
            }
        }
        Ok(events)
    }

    // A comment, an `event:`, an `id:` or a `retry:` line says nothing that a wire reads.
    fn field(&mut self, line: &[u8]) {
        let line = String::from_utf8_lossy(line);
        let line = if std::mem::replace(&mut self.started, true) {
            &line
        } else {
            line.trim_start_matches('\u{feff}')
        };
        let value = match line.split_once(':') {
            Some(("data", value)) => value.strip_prefix(' ').unwrap_or(value),
            None if line == "data" => "",
            _ => return,
        };
        self.data.push_str(value);
        self.data.push('\n');
    }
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

/// The JSON of an event's data, which a wire's stream always writes. A failure doesn't name the data, which may hold
/// the conversation, which no log keeps.
fn json(data: &str) -> Result<Value, String> {
    serde_json::from_str(data).map_err(|_| "an event isn't JSON".to_owned())
}

/// The arguments of a tool call, from the text that a stream wrote them in: its JSON, or the text itself
/// when it isn't JSON, which the run answers as a mistake that the model can correct.
fn arguments(text: &str) -> Value {
    if text.trim().is_empty() {
        return Value::Object(serde_json::Map::new());
    }
    serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_owned()))
}
