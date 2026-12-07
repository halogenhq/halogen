use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnBase, is_false};
use crate::{Color, Icon};

/// A column whose cell is an on/off switch that writes the record's boolean column, through the
/// column-update endpoint, as it is flipped.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ToggleColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// The icon in the switch's thumb while it is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_icon: Option<Icon>,
    /// The icon in the switch's thumb while it is off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off_icon: Option<Icon>,
    /// The switch's color while it is on. It defaults to `primary`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_color: Option<Color>,
    /// The switch's color while it is off. It defaults to `gray`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off_color: Option<Color>,
    /// Whether the cell shows the new value only once the server saved it, rather than at once.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_optimistic: bool,
}

builtin_column!(ToggleColumn);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinColumn;
    use crate::components::column::column;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let featured = round_trip(BuiltinColumn::ToggleColumn(ToggleColumn {
            column: column("featured"),
            on_color: Some(Color::Success),
            ..ToggleColumn::default()
        }));
        assert_eq!(featured["component"], json!("ToggleColumn"));
        assert_eq!(featured["onColor"], json!("success"));
        assert!(featured.get("withoutOptimistic").is_none());
    }
}
