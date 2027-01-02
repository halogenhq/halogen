// A step sends the cookies that its persona's steps before it set, so a login or a flash carries over.

use std::collections::BTreeMap;
use std::fmt;
use std::fmt::Write as _;
use std::fs;
use std::future::Future;
use std::net::IpAddr;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use laravel::Application;
use laravel::auth::{Authenticatable, ResetPasswordEmail, VerificationEmail};
use laravel::db::{Decode, IntoExpr};
use laravel::foundation::ApplicationBuilder;
use laravel::http::client::Attachment;
use laravel::mail;
use laravel::model::{Column, Model};
use laravel::testing::{MakesHttpRequests, TestRequest, TestResponse};
use libtest_mimic::{Arguments, Completion, Failed, Trial};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::PassesMultiFactorChallenges;
use super::contract::{Wire, assert_contract};
use crate::icon_nodes;
use crate::model_column::table_rows;

type Login = dyn Fn(TestRequest, String) -> Pin<Box<dyn Future<Output = TestRequest>>> + Send + Sync;

/// The HTTP conformance cases of a directory, `conformance/http`, which a host's test target runs
/// as its own harness: each case is a test named by its path under the directory without `.json`,
/// such as `authentication/login`, which `cargo test --test conformance -- authentication/login`
/// picks.
///
/// The target declares `harness = false` in `Cargo.toml`, and its `main` returns the run's exit
/// code:
///
/// ```ignore
/// fn main() -> ExitCode {
///     HttpCases::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/http"))
///         .except("smoke")
///         .known_missing(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/known-missing.json"))
///         .acting_as_first(User::role)
///         .run(|| app::testing::configure().seed_once(app::seeders::database))
/// }
/// ```
pub struct HttpCases {
    cases: BTreeMap<String, HttpCase>,
    missing: BTreeMap<String, String>,
    login: Option<Arc<Login>>,
}

impl fmt::Debug for HttpCases {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HttpCases")
            .field("cases", &self.cases.keys())
            .field("missing", &self.missing)
            .finish_non_exhaustive()
    }
}

impl HttpCases {
    /// Reads every case under `directory`, `conformance/http`, and checks each one against the
    /// format's `case.schema.json` there.
    ///
    /// # Panics
    ///
    /// Panics when the directory can't be read, or a case isn't JSON, isn't what the format
    /// describes, or accepts a difference without a note.
    #[track_caller]
    pub fn read(directory: impl AsRef<Path>) -> Self {
        let directory = directory.as_ref();
        let mut files = Vec::new();
        collect(directory, &mut files);
        let format = {
            let path = directory.join("case.schema.json");
            let schema: Value = fs::read_to_string(&path)
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or_else(|| panic!("the cases' format {} can't be read", path.display()));
            jsonschema::validator_for(&schema).expect("the cases' format is a schema")
        };
        let cases = files
            .into_iter()
            .map(|path| {
                let name = path
                    .strip_prefix(directory)
                    .unwrap_or(&path)
                    .with_extension("")
                    .to_string_lossy()
                    .replace('\\', "/");
                let text = fs::read_to_string(&path)
                    .unwrap_or_else(|error| panic!("the case {} can't be read: {error}", path.display()));
                let json: Value =
                    serde_json::from_str(&text).unwrap_or_else(|error| panic!("the case {name} isn't JSON: {error}"));
                if let Some(error) = format.iter_errors(&json).next() {
                    panic!(
                        "the case {name} isn't what case.schema.json describes, at {}: {error}",
                        error.instance_path()
                    );
                }
                (name.clone(), HttpCase::new(name, json))
            })
            .collect();
        Self {
            cases,
            missing: BTreeMap::new(),
            login: None,
        }
    }

    /// Keeps only the cases of `area`, a directory such as `smoke`.
    ///
    /// # Panics
    ///
    /// Panics when no case is under `area`.
    #[must_use]
    #[track_caller]
    pub fn only(mut self, area: &str) -> Self {
        self.assert_area(area);
        self.cases.retain(|name, _| area_of(name) == area);
        self
    }

    /// Leaves out the cases of `area`, a directory such as `smoke`, which another app runs.
    ///
    /// # Panics
    ///
    /// Panics when no case is under `area`.
    #[must_use]
    #[track_caller]
    pub fn except(mut self, area: &str) -> Self {
        self.assert_area(area);
        self.cases.retain(|name, _| area_of(name) != area);
        self
    }

    #[track_caller]
    fn assert_area(&self, area: &str) {
        assert!(
            self.cases.keys().any(|name| area_of(name) == area),
            "no HTTP case is under {area}"
        );
    }

    /// Reads the cases that the host doesn't pass yet from the file at `path`, each with the
    /// roadmap's phase that passes it:
    ///
    /// ```json
    /// {
    ///     "description": "The cases that this app doesn't pass yet.",
    ///     "missing": [{ "case": "authentication/login", "phase": "P70" }]
    /// }
    /// ```
    ///
    /// A listed case that fails is ignored with its phase, and one that passes fails, so that it
    /// leaves the list in the change that makes it pass. A listed name that isn't a case of the run
    /// fails the run.
    ///
    /// # Panics
    ///
    /// Panics when the file can't be read, holds a key it doesn't describe, or lists a case twice
    /// or without its phase.
    #[must_use]
    #[track_caller]
    pub fn known_missing(mut self, path: impl AsRef<Path>) -> Self {
        self.missing = read_known_missing(path.as_ref());
        self
    }

    /// Acts as the user with the lowest key whose `column` holds the persona, the member who first
    /// took the role, such as `User::role` for the persona `editor`: logged in, with the panel's
    /// multi-factor challenge passed.
    ///
    /// # Panics
    ///
    /// A case panics when its persona isn't a value of the column, or no user holds it.
    #[must_use]
    pub fn acting_as_first<U, T>(mut self, column: Column<U, T>) -> Self
    where
        U: Model + Authenticatable,
        T: DeserializeOwned + IntoExpr + Clone + Decode + Send + Sync + 'static,
    {
        self.login = Some(Arc::new(move |request: TestRequest, persona: String| {
            Box::pin(async move {
                let user = first_of(column, &persona).await;
                request.acting_as_past_challenge(&user)
            }) as Pin<Box<dyn Future<Output = TestRequest>>>
        }));
        self
    }

    /// Runs each case as a test of its own, on the application that `app` configures, with the
    /// environment that the case names over the builder's own, and returns the exit code that the
    /// target's `main` returns. The arguments are libtest's: `cargo test --test conformance --
    /// lists/` runs the cases under `lists/`.
    pub fn run(self, app: impl Fn() -> ApplicationBuilder + Send + Sync + 'static) -> ExitCode {
        let app: Arc<dyn Fn() -> ApplicationBuilder + Send + Sync> = Arc::new(app);
        let Self {
            cases,
            mut missing,
            login,
        } = self;
        let mut trials: Vec<Trial> = cases
            .into_iter()
            .map(|(name, case)| {
                let phase = missing.remove(&name);
                let (app, login) = (Arc::clone(&app), login.clone());
                Trial::ignorable_test(name, move || {
                    let result = case.run(&*app, login.as_deref());
                    match settle(&case.name, result, phase.as_deref()) {
                        Ok(None) => Ok(Completion::Completed),
                        Ok(Some(reason)) => Ok(Completion::ignored_with(reason)),
                        Err(problem) => Err(Failed::from(problem)),
                    }
                })
            })
            .collect();
        if !missing.is_empty() {
            let names: Vec<String> = missing.into_keys().collect();
            trials.push(Trial::test("known-missing", move || {
                Err(format!("the known-missing cases list {names:?}, which this run has no case of").into())
            }));
        }
        libtest_mimic::run(&Arguments::from_args(), trials).exit_code()
    }
}

fn area_of(name: &str) -> &str {
    name.split_once('/').map_or(name, |(area, _)| area)
}

fn collect(directory: &Path, files: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("the cases' directory {} can't be read: {error}", directory.display()));
    for entry in entries {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "json")
            && path.file_name().is_some_and(|name| name != "case.schema.json")
        {
            files.push(path);
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KnownMissing {
    #[serde(rename = "description")]
    _description: String,
    missing: Vec<Missing>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Missing {
    case: String,
    phase: String,
}

#[track_caller]
fn read_known_missing(path: &Path) -> BTreeMap<String, String> {
    let text = fs::read_to_string(path).unwrap_or_else(|error| panic!("{} can't be read: {error}", path.display()));
    parse_known_missing(&text).unwrap_or_else(|problem| panic!("{}: {problem}", path.display()))
}

fn parse_known_missing(text: &str) -> Result<BTreeMap<String, String>, String> {
    let file: KnownMissing = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let mut missing = BTreeMap::new();
    for entry in file.missing {
        if entry.phase.trim().is_empty() {
            return Err(format!("{} is listed without the phase that passes it", entry.case));
        }
        if missing.insert(entry.case.clone(), entry.phase).is_some() {
            return Err(format!("{} is listed twice", entry.case));
        }
    }
    Ok(missing)
}

// A known-missing case that passes fails too.
fn settle(name: &str, result: Result<(), String>, phase: Option<&str>) -> Result<Option<String>, String> {
    match (result, phase) {
        (Ok(()), None) => Ok(None),
        (Ok(()), Some(phase)) => Err(format!(
            "{name} passes: take it off the known-missing cases, which list it for {phase}"
        )),
        (Err(_), Some(phase)) => Ok(Some(format!("passes from {phase}"))),
        (Err(problem), None) => Err(problem),
    }
}

pub(super) async fn first_of<U, T>(column: Column<U, T>, persona: &str) -> U
where
    U: Model,
    T: DeserializeOwned + IntoExpr + Clone + Decode + Send + Sync + 'static,
{
    let value: T = serde_json::from_value(Value::String(persona.to_owned())).unwrap_or_else(|error| {
        panic!(
            "the persona {persona} isn't a value of {}'s {}: {error}",
            U::META.name,
            column.name()
        )
    });
    table_rows::<U>()
        .filter(column.eq(value))
        .order_by(U::META.key.name())
        .first::<U>()
        .await
        .unwrap_or_else(|error| panic!("the users of the persona {persona} can't be read: {error}"))
        .unwrap_or_else(|| panic!("no {}'s {} is {persona}", U::META.name, column.name()))
}

fn panic_message(panic: &(dyn std::any::Any + Send)) -> String {
    panic
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| panic.downcast_ref::<&str>().map(|message| (*message).to_owned()))
        .unwrap_or_else(|| "the case panicked".to_owned())
}

#[derive(Debug)]
struct HttpCase {
    name: String,
    case: Case,
}

impl HttpCase {
    #[track_caller]
    fn new(name: String, json: Value) -> Self {
        let case: Case =
            serde_json::from_value(json).unwrap_or_else(|error| panic!("the case {name} isn't one: {error}"));
        for (index, step) in case.steps.iter().enumerate() {
            for accepted in [&step.response.rust, &step.response.go, &step.response.php]
                .into_iter()
                .flatten()
            {
                assert!(
                    !accepted.note.trim().is_empty(),
                    "the case {name}, step {}, accepts a difference without a note",
                    index + 1
                );
            }
        }
        Self { name, case }
    }

    fn env(&self) -> impl Iterator<Item = (&str, &str)> {
        self.case.env.iter().map(|(key, value)| (key.as_str(), value.as_str()))
    }

    fn run(&self, app: &(dyn Fn() -> ApplicationBuilder + Send + Sync), login: Option<&Login>) -> Result<(), String> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| format!("the case's runtime can't start: {error}"))?;
        // A contract check panics, as does an application that can't start.
        panic::catch_unwind(AssertUnwindSafe(|| {
            runtime.block_on(async {
                let app = app().with_envs(self.env()).create();
                app.scope(async || self.check(&app, login).await).await
            })
        }))
        .unwrap_or_else(|panic| Err(panic_message(&*panic)))
    }

    // Each persona has a browser of its own.
    async fn check(&self, app: &Application, login: Option<&Login>) -> Result<(), String> {
        let mut previous: BTreeMap<Option<&str>, Vec<TestResponse>> = BTreeMap::new();
        let mut last = LastPage::default();
        let mut renderer: Option<String> = None;
        let mut captured = BTreeMap::new();
        let mut device = Device::default();
        let mut answered: Option<Value> = None;
        let emails = self
            .case
            .steps
            .iter()
            .any(|step| step.response.reset_link.is_some() || step.response.verification_link.is_some())
            .then(mail::fake);
        for (index, step) in self.case.steps.iter().enumerate() {
            let at = format!("the case {}, step {}", self.name, index + 1);
            let persona = step.request.persona.as_deref().or(self.case.persona.as_deref());
            let before = previous.entry(persona).or_default();
            let path = step
                .request
                .path(renderer.as_deref(), &captured)
                .map_err(|problem| format!("{at} {problem}"))?;
            if let Some(seconds) = step.request.travel {
                app.travel(Duration::from_secs(seconds));
            }
            let credential = device
                .answer(step.request.passkey, answered.as_ref())
                .map_err(|problem| format!("{at} {problem}"))?;
            let mut request = step
                .request
                .build(app, path, before, &last, &captured, credential)
                .map_err(|problem| format!("{at} {problem}"))?;
            if let Some(persona) = persona {
                let login = login.ok_or_else(|| {
                    format!("{at} acts as {persona}: name the users that personas stand for with `acting_as_first`")
                })?;
                request = login(request, persona.to_owned()).await;
            }
            let response = request.await;
            let expected = step.response.expected();
            let (mut problems, page) = expected.check(app, &step.request, &response, &mut captured);
            if let (Some(want), Some(emails)) = (&expected.reset_link, &emails) {
                match emails.queued::<ResetPasswordEmail>().last() {
                    Some(sent) => capture(want, &Value::String(sent.mailable().url.clone()), &mut captured),
                    None => problems.push("no password reset email was queued".to_owned()),
                }
            }
            if let (Some(want), Some(emails)) = (&expected.verification_link, &emails) {
                match emails.queued::<VerificationEmail>().last() {
                    Some(sent) => capture(want, &Value::String(sent.mailable().url.clone()), &mut captured),
                    None => problems.push("no verification email was queued".to_owned()),
                }
            }
            if !problems.is_empty() {
                let mut message = format!("{at} ({}):", self.case.description);
                for problem in problems {
                    let _ = write!(message, "\n  {problem}");
                }
                return Err(message);
            }
            last = page.unwrap_or(last);
            renderer = renderer_of(&response.text()).map(str::to_owned).or(renderer);
            answered = serde_json::from_str(&response.text()).ok();
            before.push(response);
        }
        Ok(())
    }
}

// What the renderer sends of the page it shows.
#[derive(Debug, Default)]
struct LastPage {
    version: Option<String>,
    once_props: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    #[serde(rename = "$schema")]
    _schema: Option<String>,
    description: String,
    persona: Option<String>,
    #[serde(default)]
    env: BTreeMap<String, String>,
    steps: Vec<Step>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    request: Request,
    response: Expected,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Request {
    method: String,
    path: String,
    persona: Option<String>,
    #[serde(default)]
    query: Map<String, Value>,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    from: Option<String>,
    ip: Option<IpAddr>,
    travel: Option<u64>,
    json: Option<Value>,
    form: Option<Map<String, Value>>,
    body: Option<String>,
    #[serde(default)]
    files: BTreeMap<String, File>,
    #[serde(default)]
    inertia: bool,
    version: Option<String>,
    #[serde(default)]
    keeps_once_props: bool,
    partial: Option<Partial>,
    #[serde(default)]
    follow_redirects: bool,
    passkey: Option<Ceremony>,
}

// The ceremony that the case's authenticator answers, with the options of the step before, into the body's
// `credential`.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Ceremony {
    Create,
    Get,
}

// The case's one passkey, which the authenticator makes and then signs with, its counter growing with each use.
#[derive(Default)]
struct Device {
    #[cfg(all(any(test, feature = "testing"), feature = "passkeys"))]
    authenticator: super::FakeAuthenticator,
    #[cfg(all(any(test, feature = "testing"), feature = "passkeys"))]
    counter: u32,
}

impl Device {
    #[cfg(all(any(test, feature = "testing"), feature = "passkeys"))]
    fn answer(&mut self, ceremony: Option<Ceremony>, options: Option<&Value>) -> Result<Option<String>, String> {
        let Some(ceremony) = ceremony else {
            return Ok(None);
        };
        let options = options.ok_or("answers a passkey's ceremony after a step that answered no JSON")?;
        Ok(Some(match ceremony {
            Ceremony::Create => self.authenticator.create(options),
            Ceremony::Get => {
                self.counter += 1;
                self.authenticator.get(options, self.counter)
            }
        }))
    }

    #[cfg(not(all(any(test, feature = "testing"), feature = "passkeys")))]
    fn answer(&mut self, ceremony: Option<Ceremony>, _: Option<&Value>) -> Result<Option<String>, String> {
        match ceremony {
            Some(_) => {
                Err("answers a passkey's ceremony, which needs halogen's `testing` and `passkeys` features".into())
            }
            None => Ok(None),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Partial {
    component: String,
    #[serde(default)]
    only: Vec<String>,
    #[serde(default)]
    except: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    name: String,
    width: Option<u32>,
    height: Option<u32>,
    content: Option<String>,
}

/// The ID of the renderer that draws a page, whose bundle every language serves at the same path.
fn renderer_of(html: &str) -> Option<&str> {
    html.split("/vendor/halogen-").skip(1).find_map(|rest| {
        let (id, file) = rest.split_once('/')?;
        file.starts_with("app.js").then_some(id)
    })
}

fn meta_of<'a>(html: &'a str, name: &str) -> Option<&'a str> {
    let named = format!(r#"name="{name}""#);
    html.split("<meta ")
        .skip(1)
        .filter_map(|rest| rest.split_once('>'))
        .find(|(tag, _)| tag.contains(&named))
        .and_then(|(tag, _)| tag.split_once(r#"content=""#)?.1.split('"').next())
}

impl Request {
    fn path(&self, renderer: Option<&str>, captured: &BTreeMap<String, Value>) -> Result<String, &'static str> {
        let path = filled(&self.path, captured);
        match renderer {
            Some(renderer) => Ok(path.replace("{renderer}", renderer)),
            None if path.contains("{renderer}") => {
                Err("asks for a renderer's file before any page: start the case with a full visit")
            }
            None => Ok(path),
        }
    }

    fn build(
        &self,
        app: &Application,
        mut path: String,
        previous: &[TestResponse],
        last: &LastPage,
        captured: &BTreeMap<String, Value>,
        credential: Option<String>,
    ) -> Result<TestRequest, String> {
        if !self.query.is_empty() {
            let mut query = form_urlencoded::Serializer::new(String::new());
            for (key, value) in &self.query {
                match value {
                    Value::String(text) => query.append_pair(key, text),
                    other => query.append_pair(key, &other.to_string()),
                };
            }
            path = format!("{path}?{}", query.finish());
        }
        let mut request = match self.method.as_str() {
            "GET" => app.get(&path),
            "POST" => app.post(&path),
            "PUT" => app.put(&path),
            "PATCH" => app.patch(&path),
            "DELETE" => app.delete(&path),
            method => return Err(format!("sends {method}, which the runner doesn't")),
        };
        for response in previous {
            request = request.with_cookies_from(response);
        }
        if let Some(from) = &self.from {
            request = request.from(from);
        }
        if let Some(ip) = self.ip {
            request = request.with_ip(ip);
        }
        if let Some(json) = &self.json {
            let mut json = filled_in(json, captured);
            if let (Some(credential), Value::Object(fields)) = (credential, &mut json) {
                fields.insert("credential".to_owned(), credential.into());
            }
            request = request.json(json);
        }
        if let Some(form) = &self.form {
            let fields: Vec<(&str, String)> = form
                .iter()
                .map(|(key, value)| match value {
                    Value::String(text) => (key.as_str(), filled(text, captured)),
                    other => (key.as_str(), other.to_string()),
                })
                .collect();
            request = request.form(fields);
        }
        if let Some(body) = &self.body {
            request = request.body(body.clone());
        }
        for (field, file) in &self.files {
            let attachment = match (file.width, file.height, &file.content) {
                (Some(width), Some(height), None) => Attachment::fake_image(file.name.clone(), width, height),
                (None, None, Some(content)) => Attachment::from_data(content.clone().into_bytes(), file.name.clone()),
                _ => {
                    return Err(format!(
                        "uploads {}, which is an image's width and height or a text's content",
                        file.name
                    ));
                }
            };
            request = request.attach(field, attachment);
        }
        if self.inertia || self.partial.is_some() {
            request = request
                .header("x-inertia", "true")
                .header("x-requested-with", "XMLHttpRequest")
                .header("accept", "text/html, application/xhtml+xml");
            // The client sends its version with every request, and a redirect it follows is a visit.
            let version = self.version.as_deref().or(last.version.as_deref());
            if version.is_none() && (self.method == "GET" || self.follow_redirects) {
                return Err("is an Inertia visit before any page: start the case with a full visit".into());
            }
            if let Some(version) = version {
                request = request.header("x-inertia-version", version);
            }
            if self.keeps_once_props {
                request = request.header("x-inertia-except-once-props", last.once_props.join(","));
            }
        }
        if let Some(partial) = &self.partial {
            request = request.header("x-inertia-partial-component", &partial.component);
            if !partial.only.is_empty() {
                request = request.header("x-inertia-partial-data", partial.only.join(","));
            }
            if !partial.except.is_empty() {
                request = request.header("x-inertia-partial-except", partial.except.join(","));
            }
        }
        for (name, value) in &self.headers {
            request = request.header(name, filled(value, captured));
        }
        if self.follow_redirects {
            request = request.follow_redirects();
        }
        Ok(request)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Expected {
    status: u16,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    headers: BTreeMap<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    redirect: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    component: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    props: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    flash: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    errors: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    json: Option<Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    meta: BTreeMap<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stream: Option<Value>,
    #[serde(rename = "resetLink", skip_serializing_if = "Option::is_none")]
    reset_link: Option<Value>,
    #[serde(rename = "verificationLink", skip_serializing_if = "Option::is_none")]
    verification_link: Option<Value>,
    #[serde(default, skip_serializing)]
    rust: Option<Accepted>,
    #[serde(default, skip_serializing)]
    go: Option<Accepted>,
    #[serde(default, skip_serializing)]
    php: Option<Accepted>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Accepted {
    replace: BTreeMap<String, Value>,
    note: String,
}

impl Accepted {
    pub(super) fn replace_in(&self, expected: &mut Value) {
        for (pointer, value) in &self.replace {
            let (parent, key) = pointer.rsplit_once('/').expect("a pointer starts with `/`");
            let target = expected
                .pointer_mut(parent)
                .and_then(Value::as_object_mut)
                .unwrap_or_else(|| panic!("the accepted difference at {pointer} has no object to go in"));
            target.insert(key.replace("~1", "/").replace("~0", "~"), value.clone());
        }
    }
}

impl Expected {
    fn expected(&self) -> Expected {
        let Some(accepted) = &self.rust else {
            return self.clone();
        };
        let mut response = serde_json::to_value(self).expect("a response serializes");
        accepted.replace_in(&mut response);
        serde_json::from_value(response).expect("an accepted difference keeps the response's shape")
    }

    fn check(
        &self,
        app: &Application,
        request: &Request,
        response: &TestResponse,
        captured: &mut BTreeMap<String, Value>,
    ) -> (Vec<String>, Option<LastPage>) {
        let mut problems = Vec::new();
        let status = response.status().as_u16();
        if status != self.status {
            let body: String = response.text().chars().take(600).collect();
            let problem = match response.header("location") {
                Some(location) => format!("the status is {status}, not {}, a redirect to {location}", self.status),
                None => format!("the status is {status}, not {}: {body}", self.status),
            };
            problems.push(problem);
            return (problems, None);
        }
        for (name, want) in &self.headers {
            match (response.header(name), want) {
                (None, Value::Null) => {}
                (Some(actual), Value::Null) => problems.push(format!("the header {name} is {actual}, not absent")),
                (None, _) => problems.push(format!("the header {name} is missing")),
                (Some(actual), want) => {
                    let actual = Value::String(actual.to_owned());
                    matches(want, &actual, name, &mut problems);
                    capture(want, &actual, captured);
                }
            }
        }
        if let Some(want) = &self.redirect {
            let location = response.header("location").unwrap_or_default();
            let root = app.config().app.url.trim_end_matches('/');
            let relative = location.strip_prefix(root).unwrap_or(location);
            if want.is_object() {
                let (url, query) = location.split_once('?').unwrap_or((location, ""));
                let query: BTreeMap<_, _> = form_urlencoded::parse(query.as_bytes()).collect();
                let location = json!({ "url": url, "query": query });
                matches(want, &location, "redirect", &mut problems);
                capture(want, &location, captured);
            } else if want != relative && want != location {
                problems.push(format!("the redirect is to {location:?}, not {want}"));
            }
        }
        if let Some(json) = &self.json {
            match serde_json::from_str::<Value>(&response.text()) {
                Ok(body) => {
                    check_drawings(&body, "json", &mut problems);
                    matches(json, &body, "json", &mut problems);
                    capture(json, &body, captured);
                }
                Err(_) => problems.push(format!("the body isn't JSON: {}", response.text())),
            }
        }
        for (name, want) in &self.meta {
            let html = response.text();
            match (meta_of(&html, name), want) {
                (None, Value::Null) => {}
                (Some(content), Value::Null) => {
                    problems.push(format!("the meta tag {name} is {content:?}, not absent"));
                }
                (None, _) => problems.push(format!("the meta tag {name} is missing")),
                (Some(content), want) => matches(want, &Value::String(content.to_owned()), name, &mut problems),
            }
        }
        if let Some(body) = &self.body
            && response.text() != *body
        {
            problems.push(format!("the body is {:?}, not {body:?}", response.text()));
        }
        if let Some(want) = &self.stream {
            match read_stream(&response.text()) {
                Ok(chunks) => {
                    for (index, chunk) in chunks.iter().enumerate() {
                        assert_contract(Wire::MessageChunk, &format!("the stream's chunk {index}"), chunk);
                    }
                    let chunks = Value::Array(chunks);
                    check_drawings(&chunks, "stream", &mut problems);
                    matches(want, &chunks, "stream", &mut problems);
                    capture(want, &chunks, captured);
                }
                Err(problem) => problems.push(problem),
            }
        }
        let is_page = response.header("x-inertia") == Some("true") || self.component.is_some();
        if !is_page || response.status().is_redirection() {
            return (problems, None);
        }
        let page = super::halogen_page(response, request.partial.is_some());
        for name in page.host_props() {
            problems.push(format!(
                "the page shares the prop `{name}`, which the contract doesn't name"
            ));
        }
        let page = page.page();
        if let Some(component) = &self.component
            && &page.component != component
        {
            problems.push(format!("the component is {}, not {component}", page.component));
        }
        check_drawings(&json!([page.props, page.flash]), "page", &mut problems);
        let mut props = page.props.clone();
        let errors = props.remove("errors").unwrap_or_else(|| Value::Object(Map::new()));
        if let Some(want) = &self.props {
            let props = Value::Object(props);
            matches(want, &props, "props", &mut problems);
            capture(want, &props, captured);
        }
        if let Some(want) = &self.flash {
            let flash = Value::Object(
                page.flash
                    .iter()
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect(),
            );
            matches(want, &flash, "flash", &mut problems);
            capture(want, &flash, captured);
        }
        if let Some(want) = &self.errors {
            matches(want, &errors, "errors", &mut problems);
        }
        let last = LastPage {
            version: Some(page.version.clone()),
            once_props: page.metadata.once_props.keys().cloned().collect(),
        };
        (problems, Some(last))
    }
}

// A renderer draws an icon from the drawing that comes with its name, and from nowhere else.
fn check_drawings(answer: &Value, what: &str, problems: &mut Vec<String>) {
    let undrawn = icon_nodes::undrawn(answer);
    if !undrawn.is_empty() {
        problems.push(format!(
            "the {what} names icons without their drawings: {}",
            undrawn.join(", ")
        ));
    }
}

// The JSON of each `data:` event of a server-sent stream that ends with `data: [DONE]`.
fn read_stream(body: &str) -> Result<Vec<Value>, String> {
    let mut chunks = Vec::new();
    let mut is_done = false;
    for event in body.split("\n\n").map(str::trim).filter(|event| !event.is_empty()) {
        let Some(data) = event.strip_prefix("data: ") else {
            return Err(format!("the stream has an event that is no `data:` line: {event}"));
        };
        if is_done {
            return Err(format!("the stream goes on after `[DONE]`: {event}"));
        }
        if data == "[DONE]" {
            is_done = true;
            continue;
        }
        let chunk = serde_json::from_str(data).map_err(|_| format!("a chunk of the stream isn't JSON: {data}"))?;
        chunks.push(chunk);
    }
    if !is_done {
        return Err("the stream doesn't end with `data: [DONE]`".to_owned());
    }
    Ok(chunks)
}

/// `text` with each captured value in place of its name, as in `Bearer {token}`.
fn filled(text: &str, captured: &BTreeMap<String, Value>) -> String {
    captured.iter().fold(text.to_owned(), |text, (name, kept)| {
        let kept = kept.as_str().map_or_else(|| kept.to_string(), str::to_owned);
        text.replace(&format!("{{{name}}}"), &kept)
    })
}

fn filled_in(value: &Value, captured: &BTreeMap<String, Value>) -> Value {
    match value {
        Value::String(text) => {
            let name = text.strip_prefix('{').and_then(|text| text.strip_suffix('}'));
            match name.and_then(|name| captured.get(name)) {
                Some(kept) => kept.clone(),
                None => Value::String(filled(text, captured)),
            }
        }
        Value::Array(items) => items.iter().map(|item| filled_in(item, captured)).collect(),
        Value::Object(members) => members
            .iter()
            .map(|(name, value)| (name.clone(), filled_in(value, captured)))
            .collect(),
        other => other.clone(),
    }
}

/// Keeps the texts and the numbers that `want` names with `$capture`.
fn capture(want: &Value, actual: &Value, captured: &mut BTreeMap<String, Value>) {
    match (want, actual) {
        (Value::Object(want), Value::String(_) | Value::Number(_)) => {
            if let Some(Value::String(name)) = want.get("$capture") {
                captured.insert(name.clone(), actual.clone());
            }
        }
        // From the item that each of `$contains` matches.
        (Value::Object(want), Value::Array(actual)) => {
            for item in want.get("$contains").and_then(Value::as_array).into_iter().flatten() {
                let found = actual.iter().find(|actual| {
                    let mut problems = Vec::new();
                    matches(item, actual, "", &mut problems);
                    problems.is_empty()
                });
                if let Some(found) = found {
                    capture(item, found, captured);
                }
            }
        }
        (Value::Object(want), Value::Object(actual)) => {
            for (key, want) in want {
                capture(want, actual.get(key).unwrap_or(&Value::Null), captured);
            }
        }
        (Value::Array(want), Value::Array(actual)) => {
            for (want, actual) in want.iter().zip(actual) {
                capture(want, actual, captured);
            }
        }
        _ => {}
    }
}

// Adapted from Filament's conformance tests, under the license in LICENSE-filament.
pub(super) fn matches(want: &Value, actual: &Value, at: &str, problems: &mut Vec<String>) {
    match (want, actual) {
        (Value::String(any), _) if any == "$any" => {}
        (Value::Object(want), Value::String(_) | Value::Number(_)) if want.contains_key("$capture") => {}
        (Value::Object(want), Value::Array(actual)) if want.contains_key("$contains") => {
            for item in want["$contains"].as_array().into_iter().flatten() {
                let holds = actual.iter().any(|actual| {
                    let mut problems = Vec::new();
                    matches(item, actual, at, &mut problems);
                    problems.is_empty()
                });
                if !holds {
                    problems.push(format!("{at} holds no {item}"));
                }
            }
        }
        (Value::Object(want), Value::Object(actual)) => {
            let etc = want.get("$etc") == Some(&Value::Bool(true));
            for (key, value) in want.iter().filter(|(key, _)| *key != "$etc") {
                match actual.get(key) {
                    Some(actual) if value == "$absent" => problems.push(format!("{at}.{key} is {actual}, not absent")),
                    Some(actual) => matches(value, actual, &format!("{at}.{key}"), problems),
                    None if value == "$absent" => {}
                    None => problems.push(format!("{at}.{key} is missing")),
                }
            }
            if !etc {
                for key in actual.keys().filter(|key| !want.contains_key(*key)) {
                    problems.push(format!("{at}.{key} is unexpected: {}", actual[key]));
                }
            }
        }
        (Value::Array(want), Value::Array(actual)) if want.len() == actual.len() => {
            for (index, (want, actual)) in want.iter().zip(actual).enumerate() {
                matches(want, actual, &format!("{at}[{index}]"), problems);
            }
        }
        (Value::Number(want), Value::Number(actual)) if want.as_f64() == actual.as_f64() => {}
        _ if want == actual => {}
        _ => problems.push(format!("{at} is {actual}, not {want}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stream_is_its_chunks_until_done() {
        let body = "data: {\"type\":\"start\"}\n\ndata: {\"type\":\"finish-step\"}\n\ndata: [DONE]\n\n";
        assert_eq!(
            read_stream(body),
            Ok(vec![json!({ "type": "start" }), json!({ "type": "finish-step" })])
        );
        assert!(
            read_stream("data: {\"type\":\"start\"}\n\n")
                .unwrap_err()
                .contains("[DONE]")
        );
        assert!(
            read_stream("data: [DONE]\n\ndata: {}\n\n")
                .unwrap_err()
                .contains("after")
        );
        assert!(
            read_stream("event: ping\n\ndata: [DONE]\n\n")
                .unwrap_err()
                .contains("no `data:`")
        );
    }

    fn problems(want: Value, actual: Value) -> Vec<String> {
        let mut problems = Vec::new();
        matches(&want, &actual, "props", &mut problems);
        problems
    }

    #[test]
    fn any_and_etc_loosen_the_match() {
        assert!(problems(json!({ "a": "$any", "$etc": true }), json!({ "a": [1], "b": 2 })).is_empty());
        assert_eq!(
            problems(json!({ "a": 1 }), json!({ "a": 2, "b": 3 })),
            ["props.a is 2, not 1", "props.b is unexpected: 3"]
        );
        assert_eq!(problems(json!([1, 2]), json!([1])), ["props is [1], not [1,2]"]);
    }

    #[test]
    fn contains_asks_for_some_items_of_a_list() {
        let want = json!({ "$contains": [{ "name": "b", "$etc": true }] });
        assert!(problems(want.clone(), json!([{ "name": "a" }, { "name": "b", "label": "B" }])).is_empty());
        assert_eq!(
            problems(want.clone(), json!([{ "name": "a" }])),
            [r#"props holds no {"name":"b","$etc":true}"#]
        );
        assert_eq!(problems(want, json!({})).len(), 1);
    }

    #[test]
    fn a_capture_in_contains_takes_the_item_that_matches() {
        let want = json!({ "$contains": [{ "id": { "$capture": "shared" }, "shared": true, "$etc": true }] });
        let actual = json!([{ "id": "a", "shared": false }, { "id": "b", "shared": true }]);
        let mut captured = BTreeMap::new();
        capture(&want, &actual, &mut captured);
        assert_eq!(captured, BTreeMap::from([("shared".to_owned(), json!("b"))]));
    }

    #[test]
    fn a_captured_text_goes_in_a_later_path_header_and_body() {
        let want = json!({ "plainText": { "$capture": "token" }, "$etc": true });
        let actual = json!({ "plainText": "halogen_1", "token": {} });
        assert!(problems(want.clone(), actual.clone()).is_empty());
        assert_eq!(problems(want.clone(), json!({ "plainText": {} })).len(), 1);
        let mut captured = BTreeMap::new();
        capture(&want, &actual, &mut captured);
        assert_eq!(captured, BTreeMap::from([("token".to_owned(), json!("halogen_1"))]));
        assert_eq!(
            filled("Bearer {token}, {other}", &captured),
            "Bearer halogen_1, {other}"
        );
        assert_eq!(
            filled_in(&json!({ "state": ["{token}", 1, null] }), &captured),
            json!({ "state": ["halogen_1", 1, null] })
        );
    }

    #[test]
    fn a_captured_number_stays_one_in_a_later_body() {
        let want = json!({ "version": { "$capture": "read" } });
        let actual = json!({ "version": 3 });
        assert!(problems(want.clone(), actual.clone()).is_empty());
        let mut captured = BTreeMap::new();
        capture(&want, &actual, &mut captured);
        assert_eq!(filled("/posts/{read}", &captured), "/posts/3");
        assert_eq!(
            filled_in(&json!({ "version": "{read}", "note": "at {read}" }), &captured),
            json!({ "version": 3, "note": "at 3" })
        );
    }

    #[test]
    fn an_absent_key_has_no_value() {
        let absent = json!({ "a": "$absent", "$etc": true });
        assert!(problems(absent.clone(), json!({ "b": 1 })).is_empty());
        assert_eq!(problems(absent, json!({ "a": null })), ["props.a is null, not absent"]);
    }

    #[test]
    fn a_language_takes_its_accepted_difference() {
        let response: Expected = serde_json::from_value(json!({
            "status": 200,
            "props": { "count": 1 },
            "rust": { "replace": { "/props/count": 2 }, "note": "Why." },
        }))
        .expect("a response");
        assert_eq!(response.expected().props, Some(json!({ "count": 2 })));
    }

    #[test]
    fn a_path_names_the_renderer_of_the_last_page() {
        let request: Request =
            serde_json::from_value(json!({ "method": "GET", "path": "/vendor/halogen-{renderer}/app.css" })).unwrap();
        let html = r#"<link href="http://localhost/vendor/halogen-fixture/app.css?id=1"><script src="http://localhost/vendor/halogen-fixture/app.js?id=2">"#;
        assert_eq!(renderer_of(html), Some("fixture"));
        assert_eq!(
            request.path(renderer_of(html), &BTreeMap::new()).as_deref(),
            Ok("/vendor/halogen-fixture/app.css")
        );
        assert!(request.path(renderer_of("<p>No panel</p>"), &BTreeMap::new()).is_err());
    }

    #[test]
    fn a_meta_tag_is_found_by_its_name() {
        let html = r#"<meta charset="utf-8"><meta data-inertia="robots" name="robots" content="noindex">"#;
        assert_eq!(meta_of(html, "robots"), Some("noindex"));
        assert_eq!(meta_of(html, "description"), None);
    }

    #[test]
    fn a_case_names_the_environment_it_runs_in() {
        let case = HttpCase::new(
            "realtime/record-channel-allowed".to_owned(),
            json!({
                "description": "A channel.",
                "env": { "BROADCAST_CONNECTION": "reverb", "REVERB_PORT": "443" },
                "steps": [{ "request": { "method": "GET", "path": "/" }, "response": { "status": 200 } }],
            }),
        );
        assert_eq!(
            case.env().collect::<Vec<_>>(),
            [("BROADCAST_CONNECTION", "reverb"), ("REVERB_PORT", "443")]
        );
        let guest = HttpCase::new(
            "authentication/login".to_owned(),
            json!({
                "description": "A login.",
                "steps": [{ "request": { "method": "GET", "path": "/" }, "response": { "status": 200 } }],
            }),
        );
        assert_eq!(guest.env().count(), 0);
    }

    #[test]
    fn an_area_is_the_first_directory_of_a_case() {
        assert_eq!(area_of("smoke/orders"), "smoke");
        assert_eq!(area_of("lists/query-builder"), "lists");
        assert_eq!(area_of("orders"), "orders");
    }

    #[test]
    fn a_known_missing_case_is_ignored_while_it_fails_and_fails_once_it_passes() {
        assert_eq!(settle("lists/search", Ok(()), None), Ok(None));
        assert_eq!(
            settle("lists/search", Err("differs".into()), None),
            Err("differs".into())
        );
        assert_eq!(
            settle("api/unauthenticated", Err("differs".into()), Some("T70.41")),
            Ok(Some("passes from T70.41".into()))
        );
        assert_eq!(
            settle("api/unauthenticated", Ok(()), Some("T70.41")),
            Err("api/unauthenticated passes: take it off the known-missing cases, which list it for T70.41".into())
        );
    }

    #[test]
    fn the_known_missing_cases_each_name_their_phase_once() {
        let listed = parse_known_missing(
            r#"{ "description": "Not yet.", "missing": [{ "case": "api/unauthenticated", "phase": "T70.41" }] }"#,
        );
        assert_eq!(
            listed,
            Ok(BTreeMap::from([(
                "api/unauthenticated".to_owned(),
                "T70.41".to_owned()
            )]))
        );
        assert_eq!(
            parse_known_missing(
                r#"{ "description": "Not yet.", "missing": [{ "case": "lists/search", "phase": " " }] }"#
            ),
            Err("lists/search is listed without the phase that passes it".to_owned())
        );
        assert_eq!(
            parse_known_missing(
                r#"{ "description": "Not yet.", "missing": [
                    { "case": "lists/search", "phase": "P70" },
                    { "case": "lists/search", "phase": "P71" }
                ] }"#
            ),
            Err("lists/search is listed twice".to_owned())
        );
        assert!(parse_known_missing(r#"{ "description": "Not yet.", "missing": [], "extra": true }"#).is_err());
    }
}
