use serde::{Deserialize, Serialize};

use super::{ColumnBase, is_false};

/// A column whose cell is a checkbox that writes the record's boolean column, through the
/// column-update endpoint, as it is checked.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckboxColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// Whether the cell shows the new value only once the server saved it, rather than at once.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_optimistic: bool,
}

builtin_column!(CheckboxColumn);
