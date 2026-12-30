use serde::{Deserialize, Serialize};

use super::{
    CodeKind, DateFormat, DateStyle, EntryBase, FontFamily, FontWeight, NumberFormat, PhoneFormat, TextSize,
    ValueColor, ValueIcon, ValueLabel, is_false,
};
use crate::{Color, Icon, IconPosition};

/// Read-only text under a label, which writes nothing. The record carries its value under its
/// `name`: an attribute of the record, a state that the server computes from it, or a column of a
/// related record. It shows as text, or as a badge, a number in the viewer's locale and a timestamp
/// as a date, as a [`TextColumn`](super::TextColumn) does. A list shows its items, separated by
/// commas or one per line.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// How many characters show before the text is cut, with the whole text on hover.
    pub limit: Option<u32>,
    /// How many lines the text shows before it is cut.
    pub line_clamp: Option<u8>,
    /// Whether the initials of the person that the value names show before it, in a tone that the name picks.
    #[serde(default, skip_serializing_if = "is_false")]
    pub avatar: bool,
    /// Whether a button copies the value to the clipboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub copyable: bool,
    /// Whether the value shows as a badge.
    #[serde(default, skip_serializing_if = "is_false")]
    pub badge: bool,
    /// The color of the values that `colors` doesn't name. A badge without one is gray.
    pub color: Option<Color>,
    /// The colors of the values, which win over `color`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<ValueColor>,
    /// The text shown for each value, in place of the value.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<ValueLabel>,
    /// Shows a timestamp or a date in the viewer's locale and time zone.
    pub format: Option<DateFormat>,
    /// Shows a number in the viewer's locale, or an amount of money in a currency.
    pub numeric: Option<NumberFormat>,
    /// Shows the name of the code that the value holds, such as "Vietnam" for `VN`.
    pub name_of: Option<CodeKind>,
    /// Shows a phone number that the value holds in E.164 in this format, with a link that calls it.
    pub phone: Option<PhoneFormat>,
    /// Text before the value, such as a currency sign.
    pub prefix: Option<String>,
    /// Text after the value, such as a unit.
    pub suffix: Option<String>,
    /// An icon before the value.
    pub icon: Option<Icon>,
    /// Whether a list shows one item per line, rather than separated by commas.
    #[serde(default, skip_serializing_if = "is_false")]
    pub list: bool,
    /// Whether a list's items show as bullet points, one per line.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bulleted: bool,
    /// How many items of a list show, followed by how many more there are.
    pub limit_list: Option<u32>,
    /// Whether a list that `limitList` cuts offers to show its other items, and to hide them again.
    #[serde(default, skip_serializing_if = "is_false")]
    pub expandable_limited_list: bool,
    /// The text that splits a text value into the items of a list, as in `","`.
    pub separator: Option<String>,
    /// Whether the value is HTML that the server rendered from Markdown or sanitized, which the entry
    /// shows as rich content.
    #[serde(default, skip_serializing_if = "is_false")]
    pub html: bool,
    /// How many words show before the text is cut, with the whole text on hover.
    pub words: Option<u32>,
    /// The size of the text. It defaults to small.
    pub size: Option<TextSize>,
    /// The weight of the text. It defaults to normal.
    pub weight: Option<FontWeight>,
    /// The font of the text. It defaults to the panel's sans-serif.
    pub font_family: Option<FontFamily>,
    /// How long the date of a `format` is written, medium without one.
    pub date_style: Option<DateStyle>,
    /// How long the time of a `format` is written, short without one.
    pub time_style: Option<DateStyle>,
    /// The moment shown on hover or focus of a timestamp, in this format.
    pub date_tooltip: Option<DateFormat>,
    /// The IANA time zone that a timestamp shows in, rather than the panel's.
    pub timezone: Option<String>,
    /// The color of the icon. It defaults to the muted text's.
    pub icon_color: Option<Color>,
    /// Where the icon sits: before the value by default, or after it.
    pub icon_position: Option<IconPosition>,
    /// The icons of the values, which win over `icon`: in the value's badge, or before a single value shown as text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub icons: Vec<ValueIcon>,
    /// `false` when the text stays on one line, cut at the entry's edge, rather than wrapping onto
    /// more.
    pub wrap: Option<bool>,
}

builtin!(TextEntry);
