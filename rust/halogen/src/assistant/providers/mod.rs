//! The three wires that a [`TextProvider`](super::TextProvider) speaks: Anthropic's Messages API,
//! OpenAI's Responses API, and Chat Completions, which the compatible endpoints share. Each goes
//! through the framework's HTTP client, whose fakes see every request.

mod anthropic;
mod openai;
mod openai_compatible;
#[cfg(test)]
mod tests;

use std::collections::VecDeque;
use std::fmt;
use std::future::Future;
use std::time::Duration;

use ammonia::url::Url;
use laravel::http::client::{self, PendingRequest};
use laravel::stream::{StreamExt, try_stream};
use laravel::task;
use laravel::time::ToSpan;
use serde_json::Value;

pub use self::anthropic::Anthropic;
pub use self::openai::OpenAi;
pub use self::openai_compatible::OpenAiCompatible;
use super::Settings;
use super::provider::{BoxTextProvider, ProviderError, StepEvent, StepRequest, StepStream, TextProvider};

// `conformance/assistant/providers/limits.json` holds both implementations to these.
const ATTEMPTS: u32 = 3;
const IDLE_MINUTES: i64 = 5;
const EVENT_BYTES: usize = 1 << 20;

/// Streams one step of `request` from `provider`. A refusal before the model's first event is asked again, twice at
/// most, after a 429, a 5xx or a lost connection, and a stream that sends nothing for five minutes fails. An error never
/// shows a key of the environment's that the provider echoed. `waits` hears of each wait before a request is asked
/// again.
pub(crate) async fn stream_step(
    provider: &BoxTextProvider,
    request: &StepRequest,
    waits: &(dyn Fn(Duration) + Sync),
) -> laravel::Result<StepStream> {
    let keys = keys();
    let mut events = streamed(provider, request, waits)
        .await
        .map_err(|error| redacted_error(error, &keys))?;
    Ok(Box::pin(try_stream! {
        while let Some(event) = events.next().await {
            yield event.map_err(|error| redacted_error(error, &keys))?;
        }
    }))
}

// The keys of the environment, which a provider that the host built from them may echo. An application without the
// section, as a unit test, has none.
fn keys() -> Vec<String> {
    let config = laravel::config();
    config
        .get::<Settings>()
        .into_iter()
        .flat_map(|settings| {
            [
                settings.anthropic_api_key.clone(),
                settings.openai_api_key.clone(),
                settings.ollama_api_key.clone(),
            ]
        })
        .flatten()
        .filter(|key| !key.trim().is_empty())
        .collect()
}

fn redacted_error(error: laravel::Error, keys: &[String]) -> laravel::Error {
    let (shown, debug) = (error.to_string(), format!("{error:?}"));
    if !keys
        .iter()
        .any(|key| shown.contains(key.as_str()) || debug.contains(key.as_str()))
    {
        return error;
    }
    let message = keys.iter().fold(shown, |message, key| redacted(&message, Some(key)));
    let mut failure = ProviderError::new(status(&error), message);
    if let Some(refused) = error.downcast_ref::<ProviderError>() {
        failure.retry_after = refused.retry_after;
        failure.lost = refused.lost;
    }
    failure.into()
}

async fn streamed(
    provider: &BoxTextProvider,
    request: &StepRequest,
    waits: &(dyn Fn(Duration) + Sync),
) -> laravel::Result<StepStream> {
    let mut attempt = 1;
    loop {
        let first = match quiet(provider.stream_step(request)).await? {
            Ok(mut events) => match quiet(events.next()).await? {
                Some(Ok(first)) => Ok((first, events)),
                Some(Err(error)) => Err(error),
                None => Err(ended()),
            },
            Err(error) => Err(error),
        };
        let error = match first {
            Ok((first, mut events)) => {
                return Ok(Box::pin(try_stream! {
                    let mut next = Some(first);
                    while let Some(event) = next {
                        let finished = matches!(event, StepEvent::Finish(_));
                        yield event;
                        if finished {
                            break;
                        }
                        next = Some(match quiet(events.next()).await? {
                            Some(event) => event?,
                            None => Err::<StepEvent, _>(ended())?,
                        });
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

/// The HTTP status that `error`, a provider's refusal, had, if any.
pub(crate) fn status(error: &laravel::Error) -> Option<u16> {
    error.downcast_ref::<ProviderError>().and_then(|refused| refused.status)
}

/// Whether `error`, a provider's failure of a step before its first event, leaves the step to another provider: a rate
/// limit, credits or a quota run out, a server that is overloaded, failing or timed out, or a provider that couldn't
/// be reached. A provider of the host's that falls back to another while the first is busy asks it of what the first
/// returned.
pub fn is_failoverable(error: &laravel::Error) -> bool {
    let Some(failed) = error.downcast_ref::<ProviderError>() else {
        return false;
    };
    let said = failed.message().to_lowercase();
    let out_of_credits = [
        "credit balance is too low",
        "insufficient_quota",
        "insufficient credits",
    ]
    .iter()
    .any(|words| said.contains(words));
    failed.lost
        || out_of_credits
        || said.contains("overloaded")
        || failed
            .status
            .is_some_and(|status| matches!(status, 402 | 408 | 429) || status >= 500)
}

// The wait before a refusal is asked again: `Some` for a 429, a 5xx or a lost connection, with the provider's
// `Retry-After` when it gave one.
fn transient(error: &laravel::Error) -> Option<Option<Duration>> {
    let refused = error.downcast_ref::<ProviderError>()?;
    let again = refused.lost || refused.status.is_some_and(|status| status == 429 || status >= 500);
    again.then_some(refused.retry_after)
}

async fn quiet<T>(next: impl Future<Output = T>) -> laravel::Result<T> {
    task::timeout(Duration::from_secs(IDLE_MINUTES.unsigned_abs() * 60), next)
        .await
        .map_err(|_| laravel::Error::msg(format!("the provider sent nothing for {IDLE_MINUTES} minutes")))
}

fn ended() -> laravel::Error {
    laravel::Error::msg("the provider's answer ended before the step did")
}

/// What a wire makes of each event of its stream.
trait Reader: Send + 'static {
    /// The step's events that an event's `data` gives, or the provider's own words when it reports a failure.
    fn read(&mut self, data: &str) -> Result<Vec<StepEvent>, String>;

    /// Whether the stream reached its end.
    fn is_done(&self) -> bool;
}

/// Sends `request` once as `wire` and streams what `reader` makes of its events. `key` never shows in an error.
async fn send(
    wire: &'static str,
    key: Option<String>,
    request: PendingRequest,
    mut reader: impl Reader,
) -> laravel::Result<StepStream> {
    let response = request
        .timeout(IDLE_MINUTES.minutes())
        .ensure_successful()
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

// The provider's own message, which the log gets, as a refusal's JSON body holds it, with its status and the wait that
// it asked for.
fn refused(wire: &str, key: Option<&str>, error: &client::Error) -> laravel::Error {
    let failure = match error.response() {
        Some(response) => {
            let status = response.status().as_u16();
            // The key goes before the message is read, so that no part of it stays in a body that the client cut.
            let body = redacted(&response.text(), key);
            let said = serde_json::from_str::<Value>(&body)
                .ok()
                .and_then(|body| said(&body))
                .unwrap_or(body);
            let message = redacted(&format!("{wire} answered {status}: {said}"), key);
            let mut failure = ProviderError::new(Some(status), message);
            failure.retry_after = retry_after(response);
            failure
        }
        None => {
            let message = redacted(&format!("{wire} couldn't be reached: {error}"), key);
            let mut failure = ProviderError::new(None, message);
            failure.lost = matches!(error, client::Error::Connection(_));
            failure
        }
    };
    failure.into()
}

// The wait that a refusal's `Retry-After` asks for: its seconds, or the time until its HTTP date.
fn retry_after(response: &client::Response) -> Option<Duration> {
    let value = response.header("retry-after")?.trim();
    if let Ok(seconds) = value.parse() {
        return Some(Duration::from_secs(seconds));
    }
    let date = laravel::time::fmt::rfc2822::DateTimeParser::new()
        .parse_timestamp(value)
        .ok()?;
    Some(Duration::try_from(date.duration_since(laravel::now().timestamp())).unwrap_or(Duration::ZERO))
}

/// The message of a provider's error object, as each wire writes it: `{"error": {"message": ..}}`.
fn said(body: &Value) -> Option<String> {
    body.pointer("/error/message")
        .or_else(|| body.get("message"))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

// `text` with `[redacted]` for each whole `key`, and for the start of one at its end, which a body that the client cut
// short may hold.
fn redacted(text: &str, key: Option<&str>) -> String {
    let Some(key) = key.filter(|key| !key.is_empty()) else {
        return text.to_owned();
    };
    let mut text = text.replace(key, "[redacted]");
    if let Some(start) = (4..key.len())
        .rev()
        .filter(|end| key.is_char_boundary(*end))
        .find(|end| text.ends_with(&key[..*end]))
    {
        text.truncate(text.len() - start);
        text.push_str("[redacted]");
    }
    text
}

// A wire's base URL as `Debug` shows it, without the credentials that a gateway's user, query or fragment may hold.
pub(super) fn shown_url(url: &str) -> String {
    match Url::parse(url) {
        Ok(mut url) => {
            // Only a URL that can't have them refuses a user and a password, and it has neither.
            let _ = url.set_username("");
            let _ = url.set_password(None);
            url.set_query(None);
            url.set_fragment(None);
            url.to_string()
        }
        Err(_) => "[an address that doesn't parse]".to_owned(),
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

// A wire's settings as `Debug` shows them: never the key.
fn debug(f: &mut fmt::Formatter<'_>, name: &str, base_url: &str, default_model: Option<&str>) -> fmt::Result {
    f.debug_struct(name)
        .field("base_url", &shown_url(base_url))
        .field("default_model", &default_model)
        .finish_non_exhaustive()
}
