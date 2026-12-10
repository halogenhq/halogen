use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// An editor of code, which highlights its `language` and keeps the text as written. The wire carries
/// the text, which the server parses into the column's JSON on a JSON column.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CodeEditor {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The language that the editor highlights, or none for plain text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<Language>,
    /// Whether the column takes `null`, which the renderer sends for an empty editor.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
}

builtin!(CodeEditor);

/// A language that a code editor highlights and checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum Language {
    /// JSON, which the server also requires the text to be.
    Json,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let data = round_trip(BuiltinComponent::CodeEditor(CodeEditor {
            field: field("structured_data"),
            language: Some(Language::Json),
            nullable: true,
        }));
        assert_eq!(data["component"], json!("CodeEditor"));
        assert_eq!((&data["language"], &data["nullable"]), (&json!("json"), &json!(true)));
        let plain = round_trip(BuiltinComponent::CodeEditor(CodeEditor {
            field: field("snippet"),
            ..CodeEditor::default()
        }));
        assert!(plain.get("language").is_none() && plain.get("nullable").is_none());
    }
}
