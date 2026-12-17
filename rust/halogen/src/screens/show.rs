use std::sync::LazyLock;

use serde::Serialize;
use serde_json::{Map, Value, json};

use super::{Faults, Figure, Resolved, UNAVAILABLE, resolve, view};
use crate::PanelUser;
use crate::ai::tools::{Refusal, ToolError, Toolbox};
use crate::schema::{Screen, ScreenOutput, ScreenPartKind};

/// The assistant's tool that shows the user a screen.
pub(crate) const NAME: &str = "show-screen";

const DESCRIPTION: &str = "Shows the user a screen of up to 12 parts: tables, figures, charts, records, the widgets that \
    the panel offers, and text. A part names a resource and a query as list-records takes them, never data: the panel \
    reads each part as the user, and answers with the figures that the screen shows, which your answer quotes as they \
    are. A fault names its path, such as `parts[1].date`: correct that part and show the screen again.";

// What the tool takes: the contract's `Screen`, whose definitions inline here as one schema.
const INPUT: [&str; 13] = [
    "Screen",
    "ScreenPart",
    "ScreenTable",
    "ScreenPartWidth",
    "ScreenStats",
    "ScreenStat",
    "ScreenAggregate",
    "ScreenChart",
    "ScreenChartType",
    "ScreenInterval",
    "ScreenRecord",
    "ScreenWidget",
    "ScreenText",
];

/// The tool's name, its description and the JSON Schema of what it takes.
pub(crate) fn definition() -> (&'static str, &'static str, Value) {
    (NAME, DESCRIPTION, schema().clone())
}

/// The contract's `Screen`, with the definitions that it names inlined.
pub(super) fn schema() -> &'static Value {
    static SCHEMA: LazyLock<Value> = LazyLock::new(input_schema);
    &SCHEMA
}

fn input_schema() -> Value {
    let file = |name| -> Value {
        serde_json::from_str(halogen_schema::contract::file(name)).expect("the contract's files are JSON")
    };
    let (screens, records) = (file("screens.schema.json"), file("records.schema.json"));
    let mut definitions: Map<String, Value> = INPUT
        .iter()
        .map(|name| ((*name).to_owned(), screens["$defs"][*name].clone()))
        .collect();
    definitions.insert("RecordKey".to_owned(), records["$defs"]["RecordKey"].clone());
    let definitions = serde_json::to_string(&definitions)
        .expect("JSON writes")
        .replace("./records.schema.json#/$defs/", "#/$defs/");
    let mut schema = screens["$defs"]["Screen"].clone();
    schema["$defs"] = serde_json::from_str(&definitions).expect("JSON reads what it wrote");
    schema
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

fn refused(faults: &Faults) -> Refusal {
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
    fn the_input_is_the_contracts_screen_with_nothing_left_to_fetch() {
        let (name, _, schema) = definition();
        assert_eq!(name, "show-screen");
        assert_eq!(schema["properties"]["parts"]["maxItems"], 12);
        let text = schema.to_string();
        assert!(!text.contains(".schema.json"), "{text}");
        for name in INPUT.iter().chain(&["RecordKey"]) {
            assert!(schema["$defs"].get(*name).is_some(), "{name}");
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
