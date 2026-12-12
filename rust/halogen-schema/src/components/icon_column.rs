use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{ColumnBase, ValueColor, ValueLabel, is_false};
use crate::{Color, Icon};

/// A column that shows its value as an icon: a check or a cross for a `bool`, or the icon that
/// `icons` names for the value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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
    /// The words of the values, which show beside their icons, or with `iconOnly`, on hover and
    /// focus of them. They also name the icons to assistive technology.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<ValueLabel>,
    /// Whether an icon shows alone, with its value's label on hover and focus.
    #[serde(default, skip_serializing_if = "is_false")]
    pub icon_only: bool,
    /// The size of each icon. It defaults to large.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<IconSize>,
    /// Whether the icons of a list wrap onto more lines, rather than staying on one.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
    /// Whether the URL that a row carries for the cell opens in a new tab.
    #[serde(default, skip_serializing_if = "is_false")]
    pub open_url_in_new_tab: bool,
}

builtin_column!(IconColumn);

/// The size of an [`IconColumn`]'s icons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IconSize {
    /// 12 pixels.
    #[serde(rename = "xs")]
    ExtraSmall,
    /// 16 pixels.
    #[serde(rename = "sm")]
    Small,
    /// 18 pixels.
    #[serde(rename = "md")]
    Medium,
    /// 20 pixels, the default.
    #[serde(rename = "lg")]
    Large,
    /// 24 pixels.
    #[serde(rename = "xl")]
    ExtraLarge,
    /// 32 pixels.
    #[serde(rename = "2xl")]
    TwoExtraLarge,
}

/// The icon of the cells whose value is `value`, the column's value as the record carries it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

        let audiences = round_trip(BuiltinColumn::IconColumn(IconColumn {
            column: column("audiences"),
            size: Some(IconSize::TwoExtraLarge),
            wrap: true,
            ..IconColumn::default()
        }));
        assert_eq!((&audiences["size"], &audiences["wrap"]), (&json!("2xl"), &json!(true)));
    }
}
