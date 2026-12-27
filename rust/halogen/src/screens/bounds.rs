use std::fmt::Write;
use std::sync::LazyLock;

use jsonschema::error::ValidationErrorKind;
use jsonschema::paths::{Location, LocationSegment};
use jsonschema::{Draft, ValidationError, Validator};
use serde_json::{Map, Value};

use super::Faults;
use crate::schema::Screen;

const SCREEN: [&str; 13] = [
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

// What the contract bounds that serde's types don't, such as a chart's `last` or a figure's `days`: a fault for each
// value past its bounds, under its path, so that no screen asks the database for more than the contract allows.
pub(super) fn faults(screen: &Screen) -> Faults {
    static VALIDATOR: LazyLock<Validator> = LazyLock::new(|| {
        jsonschema::options()
            .with_draft(Draft::Draft202012)
            .build(&contract())
            .expect("the contract's screen is a JSON Schema")
    });
    let mut faults = Faults::default();
    let value = serde_json::to_value(screen).expect("a screen is JSON");
    for error in VALIDATOR.iter_errors(&value) {
        add(&error, &mut faults);
    }
    faults
}

// The contract's `Screen`, whose definitions inline as one schema.
fn contract() -> Value {
    let file = |name| -> Value {
        serde_json::from_str(halogen_schema::contract::file(name)).expect("the contract's files are JSON")
    };
    let (screens, records) = (file("screens.schema.json"), file("records.schema.json"));
    let mut definitions: Map<String, Value> = SCREEN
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

// A part that fits none of the kinds holds the faults of the kind that its `type` names.
fn add(error: &ValidationError<'_>, faults: &mut Faults) {
    if let ValidationErrorKind::OneOfNotValid { context } = error.kind() {
        let named: Vec<_> = context
            .iter()
            .filter(|branch| !branch.iter().any(is_another_type))
            .collect();
        if let [branch] = named.as_slice() {
            for error in branch.iter() {
                add(error, faults);
            }
            return;
        }
    }
    faults.add(path(error.instance_path()), worded(error));
}

// The bound that a value passes, in the words of the Go implementation too.
fn worded(error: &ValidationError<'_>) -> String {
    let counted = |limit: u64, one: &str, many: &str| format!("{limit} {}", if limit == 1 { one } else { many });
    match error.kind() {
        ValidationErrorKind::Maximum { limit } => format!("At most {limit}."),
        ValidationErrorKind::Minimum { limit } => format!("At least {limit}."),
        ValidationErrorKind::MaxLength { limit } => format!("At most {}.", counted(*limit, "character", "characters")),
        ValidationErrorKind::MinLength { limit } => format!("At least {}.", counted(*limit, "character", "characters")),
        ValidationErrorKind::MaxItems { limit } => format!("At most {}.", counted(*limit, "item", "items")),
        ValidationErrorKind::MinItems { limit } => format!("At least {}.", counted(*limit, "item", "items")),
        _ => error.masked().to_string(),
    }
}

fn is_another_type(error: &ValidationError<'_>) -> bool {
    matches!(error.kind(), ValidationErrorKind::Constant { .. })
        && matches!(error.instance_path().segments().last(), Some(LocationSegment::Property(name)) if name == "type")
}

// A JSON Pointer as the model reads a path, such as `parts[1].stats[0].days`.
fn path(location: &Location) -> String {
    let mut path = String::new();
    for segment in location.segments() {
        match segment {
            LocationSegment::Index(index) => {
                let _ = write!(path, "[{index}]");
            }
            LocationSegment::Property(name) => {
                if !path.is_empty() {
                    path.push('.');
                }
                path.push_str(&name);
            }
        }
    }
    if path.is_empty() { "screen".to_owned() } else { path }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn faults_of(screen: serde_json::Value) -> Vec<(String, String)> {
        let screen: Screen = serde_json::from_value(screen).expect("a screen");
        faults(&screen)
            .iter()
            .map(|(path, message)| (path.to_owned(), message.to_owned()))
            .collect()
    }

    #[test]
    fn a_value_past_its_bounds_is_a_fault_at_its_path() {
        let faults = faults_of(json!({ "title": "The year", "parts": [
            { "type": "chart", "resource": "posts", "chart": "line", "aggregate": "count",
              "date": "published_at", "interval": "day", "last": 367 },
            { "type": "stats", "stats": [
                { "label": "Published", "resource": "posts", "aggregate": "count", "date": "published_at", "days": 367 }
            ] }
        ] }));
        let paths: Vec<&str> = faults.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(paths, ["parts[0].last", "parts[1].stats[0].days"]);
        assert_eq!(faults[0].1, "At most 366.");
    }

    #[test]
    fn too_many_parts_and_a_long_title_are_faults_too() {
        let text = json!({ "type": "text", "text": "The desk." });
        let faults = faults_of(json!({ "title": "t".repeat(121), "parts": vec![text; 13] }));
        let mut paths: Vec<&str> = faults.iter().map(|(path, _)| path.as_str()).collect();
        paths.sort_unstable();
        assert_eq!(paths, ["parts", "title"]);
    }

    #[test]
    fn a_screen_within_its_bounds_has_no_fault() {
        assert!(faults_of(json!({ "title": "The desk", "parts": [{ "type": "text", "text": "Quiet." }] })).is_empty());
    }
}
