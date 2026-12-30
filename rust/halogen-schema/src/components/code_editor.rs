use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};

/// An editor of code, which highlights its `language` and keeps the text as written. The wire carries
/// the text, which the server parses into the column's JSON on a JSON column.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeEditor {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The language that the editor highlights, or none for plain text.
    pub language: Option<Language>,
    /// Whether the column takes `null`, which the renderer sends for an empty editor.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
}

builtin!(CodeEditor);

/// A language that a code editor highlights and checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum Language {
    /// JSON, which the server also requires the text to be.
    Json,
}
