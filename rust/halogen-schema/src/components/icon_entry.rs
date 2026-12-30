use serde::{Deserialize, Serialize};

use super::{EntryBase, IconSize, ValueColor, ValueIcon, ValueLabel, is_false};
use crate::{Color, Icon};

/// An entry that shows its value as an icon, as an [`IconColumn`](super::IconColumn) does: a check
/// or a cross for a `bool`, or the icon that `icons` names for the value.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// Whether `true` shows `trueIcon` in `trueColor` and `false` shows `falseIcon` in `falseColor`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub boolean: bool,
    /// The icon of `true`. It defaults to a check.
    pub true_icon: Option<Icon>,
    /// The icon of `false`. It defaults to a cross.
    pub false_icon: Option<Icon>,
    /// The color of `true`. It defaults to success.
    pub true_color: Option<Color>,
    /// The color of `false`. It defaults to gray.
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
    pub size: Option<IconSize>,
    /// Whether the icons of a list wrap onto more lines, rather than staying on one.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
}

builtin!(IconEntry);
