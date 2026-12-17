use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use laravel::Application;
use laravel::http::Method;
use laravel::http::client::{self, FakeResponse};
use laravel::stream::StreamExt;
use serde::Deserialize;
use serde_json::Value;

use super::{Anthropic, OpenAi, OpenAiCompatible};
use crate::assistant::provider::{BoxTextProvider, ProviderError, StepRequest, TextProvider};

// A case of `conformance/assistant/providers`, which `case.schema.json` describes.
#[derive(Deserialize)]
struct Case {
    description: String,
    #[serde(default)]
    provider: Settings,
    request: StepRequest,
    sends: Option<Sends>,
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
struct Sends {
    method: String,
    url: String,
    headers: BTreeMap<String, String>,
    body: Value,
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

fn provider(wire: &str, settings: &Settings) -> BoxTextProvider {
    match wire {
        "anthropic" => {
            let mut anthropic = Anthropic::default();
            if let Some(key) = &settings.api_key {
                anthropic = anthropic.api_key(key);
            }
            if let Some(url) = &settings.base_url {
                anthropic = anthropic.base_url(url);
            }
            if let Some(model) = &settings.default_model {
                anthropic = anthropic.default_model(model);
            }
            BoxTextProvider::new(anthropic)
        }
        "openai" => {
            let mut openai = OpenAi::default();
            if let Some(key) = &settings.api_key {
                openai = openai.api_key(key);
            }
            if let Some(url) = &settings.base_url {
                openai = openai.base_url(url);
            }
            if let Some(model) = &settings.default_model {
                openai = openai.default_model(model);
            }
            BoxTextProvider::new(openai)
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
            BoxTextProvider::new(compatible)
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

// Runs each case of a wire, and says what differs from what it expects.
async fn run(wire: &str) {
    let mut problems = Vec::new();
    for (path, case) in cases(wire) {
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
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
        match provider(wire, &case.provider).stream_step(&case.request).await {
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

        let mut differs = |problem: String| problems.push(format!("{wire}/{name} ({}): {problem}", case.description));
        if events != case.events {
            differs(format!(
                "the events are\n{}\nnot\n{}",
                serde_json::to_string_pretty(&events).unwrap_or_default(),
                serde_json::to_string_pretty(&case.events).unwrap_or_default()
            ));
        }
        match (&case.error, &error) {
            (None, Some(error)) => differs(format!("the step fails: {error}")),
            (Some(_), None) => differs("the step doesn't fail".to_owned()),
            (Some(expected), Some(error)) => {
                let status = error.downcast_ref::<ProviderError>().and_then(|failure| failure.status);
                if expected.status.is_some() && status != expected.status {
                    differs(format!(
                        "the error's status is {status:?}, not {:?}: {error}",
                        expected.status
                    ));
                }
                for hidden in &expected.hides {
                    if error.to_string().contains(hidden) || format!("{error:?}").contains(hidden) {
                        differs(format!("the error shows {hidden}: {error}"));
                    }
                }
            }
            (None, None) => {}
        }

        let sent = http.sent();
        match &case.sends {
            None if !sent.is_empty() => differs(format!("{} requests are sent, not none", sent.len())),
            None => {}
            Some(sends) => {
                if sent.len() != case.answers.len() {
                    differs(format!("{} requests are sent, not {}", sent.len(), case.answers.len()));
                }
                for request in &sent {
                    if *request.method() != Method::from_bytes(sends.method.as_bytes()).expect("a method") {
                        differs(format!("a request is a {}", request.method()));
                    }
                    if request.url() != sends.url {
                        differs(format!("a request goes to {}, not {}", request.url(), sends.url));
                    }
                    for (header, value) in &sends.headers {
                        if !request.has_header(header, value) {
                            differs(format!(
                                "a request's {header} is {:?}, not {value}",
                                request.header(header)
                            ));
                        }
                    }
                    let body = request.json::<Value>().unwrap_or_default();
                    if body != sends.body {
                        differs(format!(
                            "a request's body is\n{}\nnot\n{}",
                            serde_json::to_string_pretty(&body).unwrap_or_default(),
                            serde_json::to_string_pretty(&sends.body).unwrap_or_default()
                        ));
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n\n"));
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Limits {
    attempts: u32,
    idle_seconds: i64,
    event_bytes: usize,
}

#[test]
fn every_wire_holds_to_the_shared_limits() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/assistant/providers/limits.json");
    let text = fs::read_to_string(&path).expect("the limits read");
    let limits: Limits = serde_json::from_str(&text).expect("the limits are JSON");
    assert_eq!(super::ATTEMPTS, limits.attempts);
    assert_eq!(super::IDLE_MINUTES * 60, limits.idle_seconds);
    assert_eq!(super::EVENT_BYTES, limits.event_bytes);
}

#[test]
fn an_event_is_its_data_lines_whatever_the_chunks_and_line_breaks() {
    let mut events = super::Events::default();
    let mut read = Vec::new();
    for chunk in [
        "\u{feff}: ping\r\n\r\nevent: delta\r",
        "\ndata: {\"a\":",
        "1}\ndata: 2\r\rid: 7\n",
        "data\n\n",
    ] {
        read.extend(events.feed(chunk.as_bytes()).expect("no event is too large"));
    }
    assert_eq!(read, ["{\"a\":1}\n2", ""]);
}

#[test]
fn an_event_past_the_limit_fails_before_it_ends() {
    let mut events = super::Events::default();
    let line = format!("data: {}", "x".repeat(super::EVENT_BYTES));
    assert!(events.feed(b"data: {}\n\n").is_ok());
    assert!(events.feed(line.as_bytes()).is_err());
}

#[test]
fn no_debug_shows_a_key() {
    let key = "sk-conformance-debug";
    let shown = [
        format!("{:?}", Anthropic::with_api_key(key)),
        format!("{:?}", OpenAi::with_api_key(key)),
        format!("{:?}", OpenAiCompatible::new("http://localhost:11434/v1").api_key(key)),
        format!("{:?}", BoxTextProvider::new(Anthropic::with_api_key(key))),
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
