use std::fmt::Write as _;
use std::path::Path;

use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db::{Decode, IntoExpr};
use laravel::model::{Column, Model};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::http_case::{Accepted, first_of, matches};
use crate::activity_log::key_text;
use crate::dev_mcp::DevServer;

/// The application's development server, `halogen:mcp`, as a test calls it, without its transport. With the
/// `contract-checks` feature, each answer is checked against what its tool says of it and against Halogen's contract.
///
/// ```ignore
/// let server = DevMcp::new(&app).await;
/// let posts = server
///     .call("describe-resource", json!({ "panel": "admin", "resource": "posts" }))
///     .await
///     .unwrap();
/// assert_eq!(posts["resource"]["model"], "Post");
/// ```
pub struct DevMcp {
    server: DevServer,
}

impl std::fmt::Debug for DevMcp {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DevMcp")
            .field("tools", &self.tool_names())
            .finish()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cases {
    #[serde(rename = "$schema")]
    _schema: Option<String>,
    #[serde(rename = "description")]
    _description: String,
    cases: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    description: String,
    tool: String,
    persona: Option<String>,
    arguments: Map<String, Value>,
    answer: Option<Value>,
    error: Option<Value>,
    rust: Option<Accepted>,
    #[serde(rename = "go")]
    _go: Option<Accepted>,
    #[serde(rename = "php")]
    _php: Option<Accepted>,
}

impl DevMcp {
    /// The development server of `app`.
    pub async fn new(app: &Application) -> Self {
        Self {
            server: DevServer::new(app).await,
        }
    }

    /// The names of the tools that the server lists: none where `APP_ENV` is neither `local` nor `testing`.
    pub fn tool_names(&self) -> Vec<&'static str> {
        self.server.tools().iter().map(|tool| &*tool.name).collect()
    }

    /// Calls the tool `name` with `arguments`, an object, and returns its answer, or the error that it tells the agent.
    ///
    /// # Panics
    ///
    /// Panics when the server has no such tool, or its answer isn't what the tool says of it.
    pub async fn call(&self, name: &str, arguments: Value) -> Result<Value, String> {
        let Value::Object(arguments) = arguments else {
            panic!("a tool's arguments are an object, not {arguments}");
        };
        let result = self
            .server
            .call(name, &arguments)
            .await
            .unwrap_or_else(|| panic!("the development server has no tool `{name}`"));
        #[cfg(feature = "contract-checks")]
        if let Ok(answer) = &result {
            check_answer(name, answer);
        }
        result
    }

    /// Runs the cases of the file at `path`, such as `conformance/dev-mcp/cases.json`, which every
    /// implementation answers the same. A case's persona, such as `editor`, is the user with the lowest key whose
    /// `column` holds it, and its key is the call's `as`.
    ///
    /// # Panics
    ///
    /// Panics when the file can't be read or a case's answer isn't the one expected, naming each such case.
    pub async fn assert_cases<U, T>(&self, path: impl AsRef<Path>, column: Column<U, T>)
    where
        U: Model + Authenticatable,
        T: DeserializeOwned + IntoExpr + Clone + Decode + Send + Sync + 'static,
    {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("the cases {} can't be read: {error}", path.display()));
        let Cases { cases, .. } =
            serde_json::from_str(&text).unwrap_or_else(|error| panic!("{} holds no cases: {error}", path.display()));
        assert!(!cases.is_empty(), "{} holds no case", path.display());
        let mut report = String::new();
        for mut case in cases {
            let accepted: Case = read(case.clone());
            if let Some(accepted) = accepted.rust {
                accepted.replace_in(&mut case);
            }
            let Case {
                description,
                tool,
                persona,
                mut arguments,
                answer,
                error,
                ..
            } = read(case);
            if let Some(persona) = persona {
                let user = first_of(column, &persona).await;
                let key = serde_json::to_value(user.auth_id()).expect("a user's key is JSON");
                arguments.insert("as".to_owned(), Value::String(key_text(&key)));
            }
            let mut problems = Vec::new();
            match (self.call(&tool, Value::Object(arguments)).await, answer, error) {
                (Ok(actual), Some(want), None) => matches(&want, &actual, "answer", &mut problems),
                (Err(actual), None, Some(want)) => matches(&want, &Value::String(actual), "error", &mut problems),
                (Ok(actual), ..) => problems.push(format!("the tool answers {actual}, not an error")),
                (Err(actual), ..) => problems.push(format!("the tool refuses: {actual}")),
            }
            for problem in problems {
                let _ = write!(report, "\n  {description} ({tool}): {problem}");
            }
        }
        assert!(report.is_empty(), "{}:{report}", path.display());
    }
}

fn read(case: Value) -> Case {
    serde_json::from_value(case.clone()).unwrap_or_else(|error| panic!("{case} isn't a case: {error}"))
}

#[cfg(feature = "contract-checks")]
#[track_caller]
fn check_answer(name: &str, answer: &Value) {
    use super::contract::{Wire, assert_contract};

    let tool = crate::dev_mcp::find(name).expect("a tool that answers has a definition");
    let schema = tool.output_schema.as_ref().expect("each tool says what it answers");
    let schema = Value::Object(schema.as_ref().clone());
    let validator = jsonschema::validator_for(&schema).expect("the tool's output schema is one");
    let problems: Vec<String> = validator
        .iter_errors(answer)
        .map(|error| format!("{}: {error}", error.instance_path()))
        .collect();
    assert!(
        problems.is_empty(),
        "`{name}` answers what its output schema doesn't describe:\n{}",
        problems.join("\n")
    );
    if let Some(schema) = answer.get("schema") {
        assert_contract(Wire::Resource, &format!("the schema that `{name}` answers"), schema);
    }
}
