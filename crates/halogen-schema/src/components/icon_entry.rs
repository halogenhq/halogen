use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{EntryBase, IconSize, ValueColor, ValueIcon, ValueLabel, is_false};
use crate::{Color, Icon};

/// An entry that shows its value as an icon, as an [`IconColumn`](super::IconColumn) does: a check
/// or a cross for a `bool`, or the icon that `icons` names for the value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct IconEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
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
    /// The icons of the values, unless the entry is `boolean`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub icons: Vec<ValueIcon>,
    /// The colors of the values, unless the entry is `boolean`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<ValueColor>,
    /// The words of the values, which show beside their icons, or with `iconOnly`, on hover and
    /// focus of them. They also name the icons to assistive technology.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<ValueLabel>,
    /// Whether an icon shows alone, with its value's label on hover and focus.
    #[serde(default, skip_serializing_if = "is_false")]
    pub icon_only: bool,
    /// The size of the icons. It defaults to large.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<IconSize>,
    /// Whether the icons of a list wrap onto more lines, rather than staying on one.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
}

builtin!(IconEntry);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::entry;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let published = round_trip(BuiltinComponent::IconEntry(IconEntry {
            entry: entry("published"),
            boolean: true,
            false_icon: Some(Icon::EyeOff),
            true_color: Some(Color::Info),
            ..IconEntry::default()
        }));
        assert_eq!(published["component"], json!("IconEntry"));
        assert_eq!(
            (&published["boolean"], &published["falseIcon"]),
            (&json!(true), &json!("eye-off"))
        );
        assert_eq!(published["trueColor"], json!("info"));
        for absent in ["trueIcon", "falseColor", "icons", "colors"] {
            assert!(published.get(absent).is_none(), "{absent}");
        }

        let status = round_trip(BuiltinComponent::IconEntry(IconEntry {
            entry: entry("status"),
            icons: vec![ValueIcon {
                value: json!("draft"),
                icon: Icon::Pencil,
            }],
            colors: vec![ValueColor {
                value: json!("draft"),
                color: Color::Gray,
            }],
            ..IconEntry::default()
        }));
        assert_eq!(status["icons"], json!([{ "value": "draft", "icon": "pencil" }]));
        assert_eq!(status["colors"], json!([{ "value": "draft", "color": "gray" }]));
    }
}
