//! The HTTP conformance cases: requests that a panel answers the same in every language, each read
//! from a JSON file under `conformance/http/`, sent to the host's application and checked against
//! the response that the case expects, with every page's props checked against the contract on the
//! way (`contract-checks`).
//!
//! A case names the persona it acts as, which the host turns into a user, and its steps: each one a
//! request (method, path, query, headers, a JSON, form or file body, an Inertia visit or partial
//! reload) and the response it expects (status, headers, redirect, the Inertia component, props,
//! flash, validation errors or JSON). Expected values match exactly, but `"$any"`, which matches
//! any value, and an object's `"$etc": true`, which allows keys that it doesn't name. A step sends
//! the cookies of the step before it, as a browser does, so a login or a flash carries over.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use laravel::Application;
use laravel::http::client::Attachment;
use laravel::testing::{MakesHttpRequests, TestRequest, TestResponse};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Every case under a directory of `conformance/http`, by name: its path under the directory
/// without `.json`, such as `authentication/login`.
///
/// ```ignore
/// let cases = HttpCases::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/http"));
/// cases.case("lists/search").assert_passes(&app, async |request, persona| request).await;
/// ```
#[derive(Debug)]
pub struct HttpCases {
    cases: BTreeMap<String, HttpCase>,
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
                (name.clone(), HttpCase { name, case })
            })
            .collect();
        Self { cases }
    }

    /// The cases' names, in order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.cases.keys().map(String::as_str)
    }

    /// The case `name`, such as `authentication/login`.
    ///
    /// # Panics
    ///
    /// Panics when there's no such case.
    #[track_caller]
    pub fn case(&self, name: &str) -> &HttpCase {
        self.cases
            .get(name)
            .unwrap_or_else(|| panic!("there's no HTTP case {name}: {:?}", self.cases.keys()))
    }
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

/// One HTTP conformance case, which [`HttpCases`] reads.
#[derive(Debug)]
pub struct HttpCase {
    name: String,
    case: Case,
}

impl HttpCase {
    /// What the case shows.
    pub fn description(&self) -> &str {
        &self.case.description
    }

    /// The persona that the case acts as, such as `editor`, or none for a guest.
    pub fn persona(&self) -> Option<&str> {
        self.case.persona.as_deref()
    }

    /// Sends each step's request to `app` in turn, as the step's persona or the case's, which
    /// `act_as` gives a request (`acting_as` the host's user of that persona), and asserts that each
    /// response is the one the step expects. Each persona has a browser of its own: a step sends
    /// the cookies of its persona's step before it.
    ///
    /// # Panics
    ///
    /// Panics at the first step whose response differs, naming the case, the step and each
    /// difference, or when a page's props aren't what the contract describes.
    pub async fn assert_passes(&self, app: &Application, act_as: impl AsyncFn(TestRequest, &str) -> TestRequest) {
        let mut previous: BTreeMap<Option<&str>, TestResponse> = BTreeMap::new();
        let mut version: Option<String> = None;
        for (index, step) in self.case.steps.iter().enumerate() {
            let at = format!("the case {}, step {}", self.name, index + 1);
            let persona = step.request.persona.as_deref().or(self.persona());
            let mut request = step.request.build(app, previous.get(&persona), version.as_deref(), &at);
            if let Some(persona) = persona {
                request = act_as(request, persona).await;
            }
            let response = request.await;
            let expected = step.response.expected();
            let (problems, page_version) = expected.check(app, &step.request, &response);
            if !problems.is_empty() {
                let mut message = format!("{at} ({}):", self.case.description);
                for problem in problems {
                    let _ = write!(message, "\n  {problem}");
                }
                panic!("{message}");
            }
            version = page_version.or(version);
            previous.insert(persona, response);
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    #[serde(rename = "$schema")]
    _schema: Option<String>,
    description: String,
    persona: Option<String>,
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
}
