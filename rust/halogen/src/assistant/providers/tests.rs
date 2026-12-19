use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use laravel::Application;
use laravel::ai::ProviderTarget;
use laravel::config::ai::{Anthropic, OpenAi, OpenAiCompatible};
use laravel::http::client::{self, FakeResponse};
use laravel::stream::StreamExt;
use serde::Deserialize;
use serde_json::Value;

use crate::assistant::provider::StepRequest;

// The cases whose answers Laravel's AI SDK reads otherwise than the case expects, with the reason. A listed case that
// passes fails the run, so that the list follows the SDK.
const KNOWN: &[(&str, &str)] = &[
    (
        "anthropic/oversized-event.json",
        "the SDK reads each event whole, from an endpoint that the host chose",
    ),
    (
        "openai/oversized-event.json",
        "the SDK reads each event whole, from an endpoint that the host chose",
    ),
    (
        "openai-compatible/oversized-event.json",
        "the SDK reads each event whole, from an endpoint that the host chose",
    ),
    (
        "openai-compatible/no-index.json",
        "the SDK merges the deltas that carry no index (laravel/rust-framework#1304)",
    ),
    (
        "openai-compatible/reused-index.json",
        "the SDK merges two calls that share an index (laravel/rust-framework#1304)",
    ),
    (
        "openai-compatible/empty-ids.json",
        "the SDK names a call that carries no ID `call_{index}`, which goes back to the provider as its ID; the run \
         names its calls itself",
    ),
    (
        "openai-compatible/error-after-first-event.json",
        "the SDK ends the step with `stop` on an error chunk after the first event, so a cut answer reads as a whole \
         one",
    ),
    (
        "anthropic/cut-off.json",
        "the SDK ends the step with `stop` on a stream that ends before `message_stop`, so a cut answer reads as a \
         whole one",
    ),
    (
        "openai/refusal.json",
        "the SDK drops a refusal's text and ends the step with `stop`, so the user reads nothing of it",
    ),
    (
        "openai-compatible/refusal.json",
        "the SDK drops a refusal's text and ends the step with `stop`, so the user reads nothing of it",
    ),
];

// A case of `conformance/assistant/providers`, which `case.schema.json` describes. The requests are the SDK's own, so
// `sends` is read for whether the provider sends.
#[derive(Deserialize)]
struct Case {
    description: String,
    #[serde(default)]
    provider: Settings,
    request: StepRequest,
    sends: Option<Value>,
    answers: Vec<Answer>,
    events: Vec<Value>,
    error: Option<Failure>,
}

#[derive(Default, Deserialize)]
struct Settings {
    api_key: Option<String>,
    base_url: Option<String>,
    default_model: Option<String>,
}

#[derive(Deserialize)]
struct Answer {
    status: u16,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    body: Option<Value>,
    events: Option<Vec<Event>>,
}

#[derive(Deserialize)]
struct Event {
    event: Option<String>,
    data: Value,
    #[serde(default)]
    padding: usize,
}

#[derive(Deserialize)]
struct Failure {
    status: Option<u16>,
    #[serde(default)]
    hides: Vec<String>,
}

fn application() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .create()
}

fn cases(wire: &str) -> Vec<(PathBuf, Case)> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/assistant/providers")
        .join(wire);
    let mut paths: Vec<PathBuf> = fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("{} can't be read: {error}", directory.display()))
        .map(|entry| entry.expect("a case's entry").path())
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "{} holds no case", directory.display());
    paths
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a case reads");
            let case = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            (path, case)
        })
        .collect()
}

fn provider(wire: &str, settings: &Settings) -> super::Provider {
    let key = settings.api_key.clone().unwrap_or_default();
    match wire {
        "anthropic" => {
            let mut anthropic = Anthropic::with_api_key(key);
            if let Some(url) = &settings.base_url {
                anthropic = anthropic.base_url(url);
            }
            if let Some(model) = &settings.default_model {
                anthropic = anthropic.default_model(model);
            }
            super::Provider::new(anthropic)
        }
        "openai" => {
            let mut openai = OpenAi::with_api_key(key);
            if let Some(url) = &settings.base_url {
                openai = openai.base_url(url);
            }
            if let Some(model) = &settings.default_model {
                openai = openai.default_model(model);
            }
            super::Provider::new(openai)
        }
        _ => {
            let url = settings
                .base_url
                .as_deref()
                .expect("a compatible endpoint has a base URL");
            let mut compatible = OpenAiCompatible::new(url);
            if let Some(key) = &settings.api_key {
                compatible = compatible.api_key(key);
            }
            if let Some(model) = &settings.default_model {
                compatible = compatible.default_model(model);
            }
            super::Provider::new(compatible)
        }
    }
}

fn answer(answer: &Answer) -> FakeResponse {
    let mut response = client::response().status(answer.status);
    for (name, value) in &answer.headers {
        response = response.header(name, value);
    }
    if let Some(events) = &answer.events {
        let body: String = events
            .iter()
            .map(|event| {
                let mut data = event
                    .data
                    .as_str()
                    .map_or_else(|| event.data.to_string(), str::to_owned);
                data.push_str(&" ".repeat(event.padding));
                match &event.event {
                    Some(name) => format!("event: {name}\ndata: {data}\n\n"),
                    None => format!("data: {data}\n\n"),
                }
            })
            .collect();
        response = response.header("content-type", "text/event-stream").body(body);
    }
    if let Some(body) = &answer.body {
        response = response.json(body);
    }
    response
}

// What a case gets wrong, if anything. The SDK reports a step's tokens at its end alone, so the events' `usage` is
// read from the step's end.
async fn differences(wire: &str, case: &Case) -> Vec<String> {
    let http = if case.answers.is_empty() {
        client::fake().prevent_stray_requests()
    } else {
        let answers = case
            .answers
            .iter()
            .fold(client::sequence(), |answers, one| answers.push(answer(one)));
        client::fake().with("*", answers).prevent_stray_requests()
    };

    let mut events = Vec::new();
    let mut error = None;
    match super::stream_step(&provider(wire, &case.provider), &case.request, &|_| {}).await {
        Ok(mut stream) => {
            while let Some(event) = stream.next().await {
                match event {
                    Ok(event) => events.push(serde_json::to_value(event).expect("an event serializes")),
                    Err(failure) => {
                        error = Some(failure);
                        break;
                    }
                }
            }
        }
        Err(failure) => error = Some(failure),
    }

    let mut differences = Vec::new();
    let expected: Vec<&Value> = case
        .events
        .iter()
        .filter(|event| event.get("type").and_then(Value::as_str) != Some("usage"))
        .collect();
    if events.iter().collect::<Vec<_>>() != expected {
        differences.push(format!(
            "the events are\n{}\nnot\n{}",
            serde_json::to_string_pretty(&events).unwrap_or_default(),
            serde_json::to_string_pretty(&expected).unwrap_or_default()
        ));
    }
    match (&case.error, &error) {
        (None, Some(error)) => differences.push(format!("the step fails: {error}")),
        (Some(_), None) => differences.push("the step doesn't fail".to_owned()),
        (Some(expected), Some(error)) => {
            let statuses = super::statuses(error);
            if let Some(status) = expected.status
                && !statuses.contains(&status)
            {
                differences.push(format!(
                    "the error's status is one of {statuses:?}, not {status}: {error}"
                ));
            }
            for hidden in &expected.hides {
                if error.to_string().contains(hidden) || format!("{error:?}").contains(hidden) {
                    differences.push(format!("the error shows {hidden}: {error}"));
                }
            }
        }
        (None, None) => {}
    }

    let sent = http.sent().len();
    let sends = if case.sends.is_some() { case.answers.len() } else { 0 };
    if sent != sends {
        differences.push(format!("{sent} requests are sent, not {sends}"));
    }
    differences
}

// Runs each case of a wire, and says what differs from what it expects.
async fn run(wire: &str) {
    let mut problems = Vec::new();
    for (path, case) in cases(wire) {
        let name = format!("{wire}/{}", path.file_name().unwrap_or_default().to_string_lossy());
        let differences = differences(wire, &case).await;
        match KNOWN.iter().find(|(known, _)| *known == name) {
            Some((_, reason)) if differences.is_empty() => {
                problems.push(format!("{name} passes, so it leaves the known cases: {reason}"));
            }
            Some(_) => {}
            None => problems.extend(
                differences
                    .into_iter()
                    .map(|difference| format!("{name} ({}): {difference}", case.description)),
            ),
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n\n"));
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Limits {
    attempts: u32,
    idle_seconds: u64,
}

#[test]
fn the_adapter_holds_to_the_shared_limits() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/assistant/providers/limits.json");
    let text = fs::read_to_string(&path).expect("the limits read");
    let limits: Limits = serde_json::from_str(&text).expect("the limits are JSON");
    assert_eq!(super::ATTEMPTS, limits.attempts);
    assert_eq!(super::IDLE_MINUTES * 60, limits.idle_seconds);
}

#[test]
fn an_error_that_quotes_a_key_shows_it_redacted_and_keeps_its_status() {
    let key = "sk-conformance-echoed".to_owned();
    let refused: laravel::Error =
        laravel::ai::ProviderError::new("anthropic", Some(401), format!("invalid x-api-key: {key}"), false).into();
    let shown = super::redacted(refused, std::slice::from_ref(&key));
    assert!(shown.to_string().ends_with("invalid x-api-key: [redacted]"), "{shown}");
    assert!(!format!("{shown:?}").contains(&key));
    assert_eq!(super::statuses(&shown), [401]);

    let unrelated = super::redacted(laravel::Error::msg("overloaded"), &[key]);
    assert_eq!(unrelated.to_string(), "overloaded");
}

#[test]
fn no_debug_shows_a_key() {
    let key = "sk-conformance-debug";
    let shown = [
        format!("{:?}", ProviderTarget::from(Anthropic::with_api_key(key))),
        format!("{:?}", ProviderTarget::from(OpenAi::with_api_key(key))),
        format!(
            "{:?}",
            ProviderTarget::from(OpenAiCompatible::new("http://localhost:11434/v1").api_key(key))
        ),
        format!(
            "{:?}",
            crate::assistant::Settings {
                provider: Some("anthropic".to_owned()),
                anthropic_api_key: Some(key.to_owned()),
                anthropic_model: None,
                anthropic_base_url: None,
                openai_api_key: Some(key.to_owned()),
                openai_model: None,
                openai_base_url: None,
                ollama_url: None,
                ollama_model: None,
                ollama_api_key: Some(key.to_owned()),
            }
        ),
    ];
    for shown in shown {
        assert!(!shown.contains(key), "{shown} shows the key");
    }
}

#[test]
fn no_debug_shows_a_gateway_s_credentials_that_its_url_holds() {
    let secret = "gw-secret-7f3a";
    let settings = crate::assistant::Settings {
        provider: Some("openai".to_owned()),
        anthropic_api_key: None,
        anthropic_model: None,
        anthropic_base_url: Some(format!("https://team:{secret}@gateway.example/v1")),
        openai_api_key: None,
        openai_model: None,
        openai_base_url: Some(format!("https://gateway.example/v1?api-key={secret}")),
        ollama_url: Some(format!("http://localhost:11434/v1#{secret}")),
        ollama_model: None,
        ollama_api_key: None,
    };
    let shown = format!("{settings:?}");
    assert!(!shown.contains(secret), "{shown} shows a gateway's credentials");
    assert!(shown.contains("https://gateway.example/v1"), "{shown}");
}

#[laravel::test(app = application)]
async fn anthropic_answers_its_cases(_app: Application) {
    run("anthropic").await;
}

#[laravel::test(app = application)]
async fn openai_answers_its_cases(_app: Application) {
    run("openai").await;
}

#[laravel::test(app = application)]
async fn a_compatible_endpoint_answers_its_cases(_app: Application) {
    run("openai-compatible").await;
}
