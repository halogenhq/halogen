use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};

/// An editor of pairs of text, one row per key. The wire carries them as a JSON object of strings, or as a
/// list of `[key, value]` pairs in their order where the field is `reorderable`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyValue {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The heading of the keys' column. The renderer's default is the catalog's.
    pub key_label: Option<String>,
    /// The heading of the values' column. The renderer's default is the catalog's.
    pub value_label: Option<String>,
    /// Text shown in an empty key input.
    pub key_placeholder: Option<String>,
    /// Text shown in an empty value input.
    pub value_placeholder: Option<String>,
    /// Whether the pairs keep the order that the user gives them, by dragging a row's handle or with the
    /// keyboard, as a column that holds a list of pairs does. The value is then a list of `[key, value]`
    /// pairs rather than an object.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reorderable: bool,
    /// Whether the handle alone moves a row, without the buttons that move it up and down.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_reordering_buttons: bool,
    /// Prevents adding to the list.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_adding: bool,
    /// Prevents deleting from the list.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_deleting: bool,
    /// Locks the keys of existing rows.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_editing_keys: bool,
    /// Locks row values.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_editing_values: bool,
}

builtin!(KeyValue);
