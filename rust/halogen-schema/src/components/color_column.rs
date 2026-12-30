use serde::{Deserialize, Serialize};

use super::{ColumnBase, is_false};

/// A column that shows its value, a CSS color such as `#2563eb`, as a swatch named by the color. A
/// list shows a swatch per color.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// Whether a button copies the color to the clipboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub copyable: bool,
    /// Whether the swatches of a list wrap onto more lines, rather than staying on one.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
}

builtin_column!(ColorColumn);
