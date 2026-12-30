use serde::{Deserialize, Serialize};

use super::{EntryBase, Language, is_false};

/// An entry that shows its value as code, highlighted in its `language`, in the panel's monospace
/// font. A JSON value that isn't text shows indented.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// The language that the code is highlighted as, or none for plain text.
    pub language: Option<Language>,
    /// Whether a button copies the code to the clipboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub copyable: bool,
}

builtin!(CodeEntry);
