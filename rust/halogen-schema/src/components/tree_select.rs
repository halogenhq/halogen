use serde::{Deserialize, Serialize};

use super::{FieldBase, Relationship, is_false};

/// A choice of a record of a related model whose records nest, such as a category under its parent,
/// shown as a tree. The field-options endpoint serves every option with the `parent` it sits under.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeSelect {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends when the choice is cleared.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The relationship whose related records are the tree's items.
    pub relationship: Relationship,
    /// Whether every branch starts expanded, rather than only those above the chosen record.
    #[serde(default, skip_serializing_if = "is_false")]
    pub expanded: bool,
}

builtin!(TreeSelect);
