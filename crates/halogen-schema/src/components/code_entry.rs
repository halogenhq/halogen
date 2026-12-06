use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{EntryBase, Language, is_false};

/// An entry that shows its value as code, highlighted in its `language`, in the panel's monospace
/// font. A JSON value that isn't text shows indented.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CodeEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// The language that the code is highlighted as, or none for plain text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<Language>,
    /// Whether a button copies the code to the clipboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub copyable: bool,
}

builtin!(CodeEntry);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::entry;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let data = round_trip(BuiltinComponent::CodeEntry(CodeEntry {
            entry: entry("structured_data"),
            language: Some(Language::Json),
            copyable: true,
        }));
        assert_eq!(
            (&data["component"], &data["language"], &data["copyable"]),
            (&json!("CodeEntry"), &json!("json"), &json!(true))
        );
    }
}
