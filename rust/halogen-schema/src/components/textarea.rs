use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};

/// A multi-line text input.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Textarea {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends for an empty input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The most characters the value may have.
    pub max_length: Option<usize>,
    /// The fewest characters the value may have.
    pub min_length: Option<usize>,
    /// How many lines of text the input shows. It defaults to the browser's.
    pub rows: Option<u32>,
    /// Whether the input grows with its text.
    #[serde(default, skip_serializing_if = "is_false")]
    pub autosize: bool,
    /// How many characters wide the input is. Without it, the input fills its column.
    pub cols: Option<u32>,
    /// Whether the input asks Grammarly's extension to leave it alone, as for code or a log.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_grammarly: bool,
}

builtin!(Textarea);
