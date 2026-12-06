use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A multi-line text input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Textarea {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends for an empty input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The most characters the value may have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
    /// The fewest characters the value may have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,
    /// How many lines of text the input shows. It defaults to the browser's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<u32>,
    /// Whether the input grows with its text.
    #[serde(default, skip_serializing_if = "is_false")]
    pub autosize: bool,
    /// How many characters wide the input is. Without it, the input fills its column.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cols: Option<u32>,
    /// Whether the input asks Grammarly's extension to leave it alone, as for code or a log.
    #[serde(default, skip_serializing_if = "is_false")]
    pub disable_grammarly: bool,
}

builtin!(Textarea);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, Operation};

    #[test]
    fn round_trips() {
        let body = round_trip(BuiltinComponent::Textarea(Textarea {
            field: FieldBase {
                required_on: vec![Operation::Create],
                ..field("body")
            },
            nullable: true,
            min_length: Some(3),
            rows: Some(6),
            autosize: true,
            cols: Some(40),
            disable_grammarly: true,
            ..Textarea::default()
        }));
        assert_eq!((&body["cols"], &body["disableGrammarly"]), (&json!(40), &json!(true)));
        assert_eq!(body["component"], json!("Textarea"));
        assert_eq!(body["nullable"], json!(true));
        assert_eq!(body["requiredOn"], json!(["create"]));
        assert_eq!(body["minLength"], json!(3));
        assert_eq!((&body["rows"], &body["autosize"]), (&json!(6), &json!(true)));
    }
}
