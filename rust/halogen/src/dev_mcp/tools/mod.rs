mod docs;

use std::sync::{Arc, LazyLock};

use laravel::embed::Embedded;
use rmcp::model::{JsonObject, Tool};
use serde::Deserialize;
use serde_json::{Value, json};

use self::docs::Docs;
use super::DevelopmentPanel;
use super::panel::ResourcePageName;
use crate::console::doctor;
use crate::panel::Panels;

/// `server.json` is the repository's `conformance/dev-mcp/server.json`, and `docs.json` the docs of this version,
/// which CI writes with `scripts/docs.mjs`.
const FILES: Embedded = laravel::embed!("resources/dev-mcp");

/// What the server says of itself and its tools, the same in each implementation.
#[derive(Debug, Deserialize)]
pub(super) struct Definition {
    pub(super) instructions: String,
    pub(super) closed: String,
    pub(super) tools: Vec<Tool>,
}

pub(super) static DEFINITION: LazyLock<Definition> = LazyLock::new(|| {
    let file = FILES
        .get("server.json")
        .expect("the crate embeds its tools' definitions");
    serde_json::from_slice(file).expect("the tools' definitions are JSON")
});

static DOCS: LazyLock<Option<Docs>> = LazyLock::new(|| {
    let file = FILES.get("docs.json")?;
    Some(serde_json::from_slice(file).expect("the docs' copy is JSON"))
});

pub(crate) enum Failure {
    /// What the agent can put right, in words for it.
    Refused(String),
    /// An error of the application's, which its log alone tells.
    Failed(laravel::Error),
}

impl<E: Into<laravel::Error>> From<E> for Failure {
    fn from(error: E) -> Self {
        Self::Failed(error.into())
    }
}

pub(crate) type Outcome<T> = Result<T, Failure>;

pub(crate) fn find(name: &str) -> Option<&'static Tool> {
    DEFINITION.tools.iter().find(|tool| tool.name == name)
}

pub(super) async fn call(tool: &Tool, arguments: &JsonObject) -> Outcome<Value> {
    check(tool, arguments).map_err(Failure::Refused)?;
    let argument = |name: &str| arguments.get(name).and_then(Value::as_str);
    let required = |name: &str| argument(name).unwrap_or_default();
    match &*tool.name {
        "search-docs" => docs()?.search(required("query"), argument("page")),
        "read-doc" => docs()?.read(required("page"), argument("heading")),
        "list-resources" => {
            let panels: Vec<_> = panels().await?.iter().map(|panel| panel.summary()).collect();
            Ok(json!({ "panels": panels }))
        }
        "describe-resource" => panel(required("panel")).await?.describe(required("resource")),
        "page-schema" => {
            let page: ResourcePageName = serde_json::from_value(required("page").into())?;
            let panel = panel(required("panel")).await?;
            panel.page_schema(required("resource"), page, required("as")).await
        }
        "doctor" => Ok(serde_json::to_value(
            doctor::checkups(&*laravel::resolve::<Panels>().await?).await?,
        )?),
        name => unreachable!("the tool `{name}` has a definition and no answer"),
    }
}

// rmcp hands over a raw tool's arguments as the client sent them.
fn check(tool: &Tool, arguments: &JsonObject) -> Result<(), String> {
    let schema = &tool.input_schema;
    let properties = schema["properties"].as_object().expect("a tool's input is an object");
    if let Some(unknown) = arguments.keys().find(|name| !properties.contains_key(*name)) {
        return Err(format!("Unknown argument `{unknown}`."));
    }
    let required = schema["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str);
    if let Some(missing) = required.into_iter().find(|name| !arguments.contains_key(*name)) {
        return Err(format!("`{missing}` is required."));
    }
    for (name, value) in arguments {
        if !value.is_string() {
            return Err(format!("`{name}` must be a string."));
        }
        if let Some(values) = properties[name]["enum"].as_array()
            && !values.contains(value)
        {
            let values: Vec<_> = values.iter().filter_map(Value::as_str).collect();
            return Err(format!("`{name}` must be one of: {}.", values.join(", ")));
        }
    }
    Ok(())
}

fn docs() -> Outcome<&'static Docs> {
    DOCS.as_ref().ok_or_else(|| {
        Failure::Refused("This build of Halogen holds no docs. Read them at https://halogenhq.dev.".to_owned())
    })
}

async fn panels() -> laravel::Result<Vec<Arc<dyn DevelopmentPanel>>> {
    Ok(laravel::resolve::<Panels>().await?.development())
}

async fn panel(id: &str) -> Outcome<Arc<dyn DevelopmentPanel>> {
    let panels = panels().await?;
    if let Some(panel) = panels.iter().find(|panel| panel.id() == id) {
        return Ok(Arc::clone(panel));
    }
    let ids: Vec<_> = panels.iter().map(|panel| panel.id()).collect();
    Err(Failure::Refused(format!(
        "The application has no panel `{id}`. Its panels: {}.",
        ids.join(", ")
    )))
}
