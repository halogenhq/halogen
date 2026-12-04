use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnBase, ValueColor, is_false};
use crate::{Color, Icon};

/// A column that shows its value as an icon: a check or a cross for a `bool`, or the icon that
/// `icons` names for the value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct IconColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// Whether `true` shows `trueIcon` in `trueColor` and `false` shows `falseIcon` in `falseColor`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub boolean: bool,
    /// The icon of `true`. It defaults to a check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub true_icon: Option<Icon>,
    /// The icon of `false`. It defaults to a cross.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub false_icon: Option<Icon>,
    /// The color of `true`. It defaults to success.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub true_color: Option<Color>,
    /// The color of `false`. It defaults to danger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub false_color: Option<Color>,
    /// The icons of the cells by their value, unless the column is `boolean`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub icons: Vec<ValueIcon>,
    /// The colors of the cells by their value, unless the column is `boolean`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<ValueColor>,
}

builtin_column!(IconColumn);

/// The icon of the cells whose value is `value`, the column's value as the record carries it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ValueIcon {
    /// The value, as the record carries it.
    pub value: Value,
    /// The icon shown for the value.
    pub icon: Icon,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinColumn;
    use crate::components::column::column;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let published = round_trip(BuiltinColumn::IconColumn(IconColumn {
            column: column("published"),
            boolean: true,
            true_icon: Some(Icon::Eye),
            false_color: Some(Color::Gray),
            ..IconColumn::default()
        }));
        assert_eq!(published["component"], json!("IconColumn"));
        assert_eq!(published["boolean"], json!(true));
        assert_eq!(published["trueIcon"], json!("eye"));
        assert_eq!(published["falseColor"], json!("gray"));
        for absent in ["falseIcon", "trueColor", "icons", "colors"] {
            assert!(published.get(absent).is_none(), "{absent}");
        }

        let status = round_trip(BuiltinColumn::IconColumn(IconColumn {
            column: column("status"),
            icons: vec![ValueIcon {
                value: json!("draft"),
                icon: Icon::Pencil,
            }],
            ..IconColumn::default()
        }));
        assert!(status.get("boolean").is_none());
        assert_eq!(status["icons"], json!([{ "value": "draft", "icon": "pencil" }]));
    }
}
