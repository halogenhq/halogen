use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, ColumnSpan};
use crate::Operation;

/// Read-only text under a label, which writes nothing. The record carries its value under its
/// `name`: an attribute of the record, or a state that the server computes from it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextEntry {
    /// The key of the entry's value in the record.
    pub name: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_on: Vec<Operation>,
    /// Text shown when the entry has no value, as on the create page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helper_text: Option<String>,
    /// How many of its grid's columns the component spans, which defaults to what its grid sets.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_span: Breakpoints<ColumnSpan>,
    /// The column of its grid that the component starts at.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_start: Breakpoints<u8>,
}

builtin!(TextEntry);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let created = round_trip(BuiltinComponent::TextEntry(TextEntry {
            name: "created_at".into(),
            label: "Created".into(),
            hidden_on: vec![Operation::Create],
            placeholder: Some("Not saved yet".into()),
            ..TextEntry::default()
        }));
        assert_eq!(
            created,
            json!({
                "component": "TextEntry",
                "name": "created_at",
                "label": "Created",
                "hiddenOn": ["create"],
                "placeholder": "Not saved yet",
            })
        );
    }
}
