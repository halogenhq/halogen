use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnBase, is_false};

/// A column whose cell is a checkbox that writes the record's boolean column, through the
/// column-update endpoint, as it is checked.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinColumn;
    use crate::components::column::column;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let pinned = round_trip(BuiltinColumn::CheckboxColumn(CheckboxColumn {
            column: column("pinned"),
            without_optimistic: true,
        }));
        assert_eq!(pinned["component"], json!("CheckboxColumn"));
        assert_eq!(pinned["withoutOptimistic"], json!(true));
    }
}
