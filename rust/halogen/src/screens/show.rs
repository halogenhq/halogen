use serde::Serialize;
use serde_json::{Map, Value, json};

use super::{Faults, Figure, Resolved, UNAVAILABLE, resolve, view};
use crate::PanelUser;
use crate::ai::tools::{Refusal, ToolError, Toolbox};
use crate::records::MAX_PER_PAGE;
use crate::schema::{Screen, ScreenOutput, ScreenPartKind};

/// The assistant's tool that shows the user a screen.
pub(crate) const NAME: &str = "show-screen";

pub(crate) const DESCRIPTION: &str = "Shows the user a screen of tables, figures, charts, records, texts and the \
    panel's widgets. A part carries a query, never data: a `resource` with what its list takes, as describe-resources \
    gives it. The panel reads each part as the user and answers with the figures that the screen shows, which you \
    quote as they are. `column` is what every `aggregate` but `count` computes over. A stat with a `date` column \
    covers its last `days`. A chart takes either a `date` column, with an `interval` and how many of them in `last`, \
    or a column to group `by`. A record takes its `key`, and a text its Markdown in `text`. A fault names its path, \
    such as `parts[1].date`: correct that part and show the screen again.";

/// The JSON Schema of what the tool takes, with the widgets that the panel offers. The members of every kind of part lie
/// side by side, which takes the model fewer tokens, and the server checks each part by its type.
pub(crate) fn parameters(widgets: &[&str]) -> Value {
    let text = json!({ "type": "string" });
    let key = json!({ "type": ["string", "integer"] });
    let days = json!({ "type": "integer", "minimum": 1, "maximum": 366 });
    let aggregate = json!({ "enum": ["count", "sum", "avg", "min", "max"] });
    let query = [
        ("resource", text.clone()),
        ("parent", key.clone()),
        ("tab", text.clone()),
        ("lens", text.clone()),
        ("search", words(0, 1_000)),
        ("filters", json!({ "type": "object" })),
        ("aggregate", aggregate),
        ("column", text.clone()),
        ("date", text.clone()),
    ];
    let mut stat = members(query.clone());
    stat.extend(members([("label", words(1, 120)), ("days", days.clone())]));
    let stats = object(&["label", "resource", "aggregate"], stat);
    let mut part = members(query);
    part.extend(members([
        ("width", json!({ "enum": ["full", "half", "third"] })),
        ("heading", words(0, 120)),
        ("sort", text.clone()),
        ("group", text.clone()),
        ("columns", json!({ "type": "array", "items": text, "minItems": 1 })),
        (
            "per_page",
            json!({ "type": "integer", "minimum": 1, "maximum": MAX_PER_PAGE }),
        ),
        (
            "stats",
            json!({ "type": "array", "minItems": 1, "maxItems": 6, "items": stats }),
        ),
        ("chart", json!({ "enum": ["line", "bar", "area", "pie"] })),
        ("interval", json!({ "enum": ["day", "week", "month", "year"] })),
        ("last", days),
        ("by", text),
        ("key", key),
        ("text", words(1, 5_000)),
    ]));
    let mut kinds = vec!["table", "stats", "chart", "record", "text"];
    if !widgets.is_empty() {
        kinds.push("widget");
        part.insert("widget".to_owned(), json!({ "enum": widgets }));
    }
    part.insert("type".to_owned(), json!({ "enum": kinds }));
    let parts = object(&["type"], part);
    object(
        &["title", "parts"],
        members([
            ("title", words(1, 120)),
            ("description", words(0, 500)),
            (
                "parts",
                json!({ "type": "array", "minItems": 1, "maxItems": 12, "items": parts }),
            ),
        ]),
    )
}

fn members<const N: usize>(members: [(&str, Value); N]) -> Map<String, Value> {
    members
        .into_iter()
        .map(|(name, schema)| (name.to_owned(), schema))
        .collect()
}

fn object(required: &[&str], properties: Map<String, Value>) -> Value {
    json!({ "type": "object", "required": required, "additionalProperties": false, "properties": properties })
}

fn words(least: u64, most: u64) -> Value {
    match least {
        0 => json!({ "type": "string", "maxLength": most }),
        least => json!({ "type": "string", "minLength": least, "maxLength": most }),
    }
}

#[derive(Serialize)]
struct Shown<'a> {
    url: &'a str,
    parts: Vec<ShownPart>,
}

#[derive(Serialize)]
struct ShownPart {
    path: String,
    r#type: ScreenPartKind,
    figures: Vec<Figure>,
}

/// Shows the screen that `input` composes, whose page answers at `url` and each part's data at `{url}/{index}`:
/// what the model reads, the figures that each part shows, and what the user's browser draws. A screen with a fault
/// is refused whole, with each fault under its path.
pub(crate) async fn call<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    input: Map<String, Value>,
    url: &str,
) -> Result<(Value, ScreenOutput), Refusal> {
    let screen: Screen = serde_json::from_value(Value::Object(input))
        .map_err(|error| ToolError::new("invalid", format!("The screen isn't valid: {error}.")))?;
    let (parts, faults) = resolve(toolbox, &screen).await?;
    if !faults.is_empty() {
        return Err(refused(&faults));
    }
    let unavailable = toolbox.panel.trans(UNAVAILABLE, &[]);
    let mut shown = view(&screen, &parts, &faults, &unavailable, |index| format!("{url}/{index}"));
    shown.url = Some(url.to_owned());
    let figures = parts
        .into_iter()
        .zip(&shown.parts)
        .enumerate()
        .filter_map(|(index, (part, view))| match part {
            Some(Resolved::Data { figures, .. }) => Some(ShownPart {
                path: format!("parts[{index}]"),
                r#type: view.r#type,
                figures,
            }),
            _ => None,
        })
        .collect();
    let answer =
        serde_json::to_value(Shown { url, parts: figures }).map_err(|error| Refusal::Internal(error.into()))?;
    Ok((answer, ScreenOutput { screen: shown }))
}

pub(crate) fn refused(faults: &Faults) -> Refusal {
    let said: Vec<String> = faults
        .iter()
        .map(|(path, message)| format!("{path}: {message}"))
        .collect();
    ToolError::new("invalid", format!("The screen isn't valid. {}", said.join(" ")))
        .with("faults", json!(faults))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tool_is_the_shared_one_by_the_widgets_that_the_panel_offers() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/assistant/show-screen.json");
        let shared: Value =
            serde_json::from_str(&std::fs::read_to_string(path).expect("the tool reads")).expect("the tool is JSON");
        for case in shared["cases"].as_array().expect("the cases") {
            let widgets: Vec<&str> = case["widgets"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            let tool = json!({ "name": NAME, "description": DESCRIPTION, "parameters": parameters(&widgets) });
            assert_eq!(case["tool"], tool, "{widgets:?}");
        }
    }

    #[test]
    fn a_screen_with_faults_is_refused_with_each_path_and_its_reason() {
        let mut faults = Faults::default();
        faults.add("parts[1].date", "`votes` isn't a date column.");
        faults.add(
            "parts[2].columns[0]",
            "These records have no column `fee` that you may read.",
        );
        let Refusal::Tool(error) = refused(&faults) else {
            panic!("a fault is the model's to correct");
        };
        assert_eq!(error.code, "invalid");
        assert_eq!(
            error.message,
            "The screen isn't valid. parts[1].date: `votes` isn't a date column. parts[2].columns[0]: These records have \
             no column `fee` that you may read."
        );
        assert_eq!(
            error.details["faults"],
            json!([
                { "path": "parts[1].date", "message": "`votes` isn't a date column." },
                { "path": "parts[2].columns[0]", "message": "These records have no column `fee` that you may read." }
            ])
        );
    }
}
