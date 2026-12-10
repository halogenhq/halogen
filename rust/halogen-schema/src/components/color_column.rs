use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnBase, is_false};

/// A column that shows its value, a CSS color such as `#2563eb`, as a swatch named by the color. A
/// list shows a swatch per color.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinColumn;
    use crate::components::column::column;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let color = round_trip(BuiltinColumn::ColorColumn(ColorColumn {
            column: column("color"),
            copyable: true,
            ..ColorColumn::default()
        }));
        assert_eq!(color["component"], json!("ColorColumn"));
        assert_eq!(color["copyable"], json!(true));
        assert!(color.get("wrap").is_none());
    }
}
