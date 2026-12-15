//! The HTTP conformance cases: requests that a panel answers the same in every language, each read
//! from a JSON file under `conformance/http/`, sent to the host's application and checked against
//! the response that the case expects, with every page's props checked against the contract on the
//! way (`contract-checks`).
//!
//! A case names the persona it acts as, which the host turns into a user, the environment that the
//! application runs it with, and its steps: each one a request (method, path, query, headers, a
//! JSON, form or file body, an Inertia visit or partial reload) and the response it expects
//! (status, headers, redirect, the Inertia component, props, flash, validation errors or JSON).
//! Expected values match exactly, but `"$any"`, which matches any value, and an object's
//! `"$etc": true`, which allows keys that it doesn't name. A step sends the cookies of its persona's
//! step before it, as a browser does, so a login or a flash carries over.

use std::collections::BTreeMap;
use std::fmt;
use std::fmt::Write as _;
use std::fs;
use std::future::Future;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::ExitCode;
use std::sync::Arc;

use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db::{Decode, IntoExpr};
use laravel::foundation::ApplicationBuilder;
use laravel::http::client::Attachment;
use laravel::model::{Column, Model};
use laravel::testing::{MakesHttpRequests, TestRequest, TestResponse};
use libtest_mimic::{Arguments, Completion, Failed, Trial};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::PassesMultiFactorChallenges;
use crate::model_column::table_rows;

/// What signs a request in as a persona's user.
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
    /// format's `case.schema.json` there, with the `contract-checks` feature.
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
        #[cfg(feature = "contract-checks")]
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
                #[cfg(feature = "contract-checks")]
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
                request.acting_as(&user).with_multi_factor_challenge_passed(&user)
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

/// The area of the case `name`, its first directory.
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

/// What a case's result makes of its test: a pass, an ignored test with its reason for a case
/// that the host doesn't pass yet, or a failure, which a known-missing case that passes is too.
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

/// The user with the lowest key whose `column` holds `persona`.
async fn first_of<U, T>(column: Column<U, T>, persona: &str) -> U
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

/// One HTTP conformance case, which [`HttpCases`] reads.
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
            for accepted in [&step.response.rust, &step.response.go].into_iter().flatten() {
                assert!(
                    !accepted.note.trim().is_empty(),
                    "the case {name}, step {}, accepts a difference without a note",
                    index + 1
                );
            }
        }
        Self { name, case }
    }

    /// The environment that the application runs the case with, over the host's own.
    fn env(&self) -> impl Iterator<Item = (&str, &str)> {
        self.case.env.iter().map(|(key, value)| (key.as_str(), value.as_str()))
    }

    /// Runs the case on a runtime of its own, as `#[laravel::test]` runs a test, in an application
    /// that `app` builds with the case's environment.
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

    /// Sends each step's request to `app` in turn, as the step's persona or the case's, and
    /// returns the first step whose response differs, naming each difference. Each persona has a
    /// browser of its own: a step sends the cookies of its persona's step before it.
    async fn check(&self, app: &Application, login: Option<&Login>) -> Result<(), String> {
        let mut previous: BTreeMap<Option<&str>, TestResponse> = BTreeMap::new();
        let mut version: Option<String> = None;
        for (index, step) in self.case.steps.iter().enumerate() {
            let at = format!("the case {}, step {}", self.name, index + 1);
            let persona = step.request.persona.as_deref().or(self.case.persona.as_deref());
            let mut request = step.request.build(app, previous.get(&persona), version.as_deref(), &at);
            if let Some(persona) = persona {
                let login = login.ok_or_else(|| {
                    format!("{at} acts as {persona}: name the users that personas stand for with `acting_as_first`")
                })?;
                request = login(request, persona.to_owned()).await;
            }
            let response = request.await;
            let (problems, page_version) = step.response.expected().check(app, &step.request, &response);
            if !problems.is_empty() {
                let mut message = format!("{at} ({}):", self.case.description);
                for problem in problems {
                    let _ = write!(message, "\n  {problem}");
                }
                return Err(message);
            }
            version = page_version.or(version);
            previous.insert(persona, response);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    #[serde(rename = "$schema")]
    _schema: Option<String>,
    description: String,
    persona: Option<String>,
    /// Environment variables that the app runs the case with, over the runner's own.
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
    /// Who sends the request instead of the case's persona.
    persona: Option<String>,
    #[serde(default)]
    query: Map<String, Value>,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    /// The page the request is sent from, its `Referer`, where a redirect back leads.
    from: Option<String>,
    json: Option<Value>,
    form: Option<Map<String, Value>>,
    #[serde(default)]
    files: BTreeMap<String, File>,
    /// Whether the request is an Inertia visit, as the renderer sends it.
    #[serde(default)]
    inertia: bool,
    /// The asset version that an Inertia visit sends, instead of the last page's.
    version: Option<String>,
    partial: Option<Partial>,
    #[serde(default)]
    follow_redirects: bool,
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

/// A file that a request uploads: an image of the size given, or text.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    name: String,
    width: Option<u32>,
    height: Option<u32>,
    content: Option<String>,
}

impl Request {
    fn build(
        &self,
        app: &Application,
        previous: Option<&TestResponse>,
        version: Option<&str>,
        at: &str,
    ) -> TestRequest {
        let mut path = self.path.clone();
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
            method => panic!("{at} sends {method}, which the runner doesn't"),
        };
        if let Some(previous) = previous {
            request = request.with_cookies_from(previous);
        }
        if let Some(from) = &self.from {
            request = request.from(from);
        }
        if let Some(json) = &self.json {
            request = request.json(json);
        }
        if let Some(form) = &self.form {
            let fields: Vec<(&str, String)> = form
                .iter()
                .map(|(key, value)| match value {
                    Value::String(text) => (key.as_str(), text.clone()),
                    other => (key.as_str(), other.to_string()),
                })
                .collect();
            request = request.form(fields);
        }
        for (field, file) in &self.files {
            let attachment = match (file.width, file.height, &file.content) {
                (Some(width), Some(height), None) => Attachment::fake_image(file.name.clone(), width, height),
                (None, None, Some(content)) => Attachment::from_data(content.clone().into_bytes(), file.name.clone()),
                _ => panic!(
                    "{at} uploads {}, which is an image's width and height or a text's content",
                    file.name
                ),
            };
            request = request.attach(field, attachment);
        }
        if self.inertia || self.partial.is_some() {
            request = request
                .header("x-inertia", "true")
                .header("x-requested-with", "XMLHttpRequest")
                .header("accept", "text/html, application/xhtml+xml");
            // The client sends its version with every request, and a redirect it follows is a visit.
            let version = self.version.as_deref().or(version);
            if version.is_none() && (self.method == "GET" || self.follow_redirects) {
                panic!("{at} is an Inertia visit before any page: start the case with a full visit");
            }
            if let Some(version) = version {
                request = request.header("x-inertia-version", version);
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
            request = request.header(name, value);
        }
        if self.follow_redirects {
            request = request.follow_redirects();
        }
        request
    }
}

/// The response that a step expects, with the differences that each language's may have, accepted
/// on purpose.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Expected {
    status: u16,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    headers: BTreeMap<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    redirect: Option<String>,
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
    #[serde(default, skip_serializing)]
    rust: Option<Accepted>,
    #[serde(default, skip_serializing)]
    go: Option<Accepted>,
}

/// A language's accepted difference: the values that replace the shared response's, by JSON
/// pointer, and why.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Accepted {
    replace: BTreeMap<String, Value>,
    note: String,
}

impl Expected {
    /// The response that Rust gives: the shared one, with its accepted differences.
    fn expected(&self) -> Expected {
        let Some(accepted) = &self.rust else {
            return self.clone();
        };
        let mut response = serde_json::to_value(self).expect("a response serializes");
        for (pointer, value) in &accepted.replace {
            let (parent, key) = pointer.rsplit_once('/').expect("a pointer starts with `/`");
            let target = response
                .pointer_mut(parent)
                .and_then(Value::as_object_mut)
                .unwrap_or_else(|| panic!("the accepted difference at {pointer} has no object to go in"));
            target.insert(key.replace("~1", "/").replace("~0", "~"), value.clone());
        }
        serde_json::from_value(response).expect("an accepted difference keeps the response's shape")
    }

    /// What's wrong with `response`, and the asset version of the page that it holds.
    fn check(&self, app: &Application, request: &Request, response: &TestResponse) -> (Vec<String>, Option<String>) {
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
                (Some(actual), want) => matches(want, &Value::String(actual.to_owned()), name, &mut problems),
            }
        }
        if let Some(redirect) = &self.redirect {
            let location = response.header("location").unwrap_or_default();
            let root = app.config().app.url.trim_end_matches('/');
            let relative = location.strip_prefix(root).unwrap_or(location);
            if relative != redirect && location != redirect {
                problems.push(format!("the redirect is to {location:?}, not {redirect:?}"));
            }
        }
        if let Some(json) = &self.json {
            match serde_json::from_str::<Value>(&response.text()) {
                Ok(body) => matches(json, &body, "json", &mut problems),
                Err(_) => problems.push(format!("the body isn't JSON: {}", response.text())),
            }
        }
        let is_page = response.header("x-inertia") == Some("true") || self.component.is_some();
        if !is_page || response.status().is_redirection() {
            return (problems, None);
        }
        let page = super::halogen_page(response, request.partial.is_some());
        let page = page.page();
        if let Some(component) = &self.component
            && &page.component != component
        {
            problems.push(format!("the component is {}, not {component}", page.component));
        }
        let mut props = page.props.clone();
        let errors = props.remove("errors").unwrap_or_else(|| Value::Object(Map::new()));
        if let Some(want) = &self.props {
            matches(want, &Value::Object(props), "props", &mut problems);
        }
        if let Some(want) = &self.flash {
            let flash = page
                .flash
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect();
            matches(want, &Value::Object(flash), "flash", &mut problems);
        }
        if let Some(want) = &self.errors {
            matches(want, &errors, "errors", &mut problems);
        }
        (problems, Some(page.version.clone()))
    }
}

/// Compares `actual` with `want`, where `"$any"` matches any value and an object with
/// `"$etc": true` allows keys that it doesn't name.
fn matches(want: &Value, actual: &Value, at: &str, problems: &mut Vec<String>) {
    match (want, actual) {
        (Value::String(any), _) if any == "$any" => {}
        (Value::Object(want), Value::Object(actual)) => {
            let etc = want.get("$etc") == Some(&Value::Bool(true));
            for (key, value) in want.iter().filter(|(key, _)| *key != "$etc") {
                match actual.get(key) {
                    Some(actual) => matches(value, actual, &format!("{at}.{key}"), problems),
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
    use serde_json::json;

    use super::*;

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
