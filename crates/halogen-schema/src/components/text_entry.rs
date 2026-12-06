use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{DateFormat, EntryBase, NumberFormat, ValueColor, ValueLabel, is_false};
use crate::{Color, Icon};

/// Read-only text under a label, which writes nothing. The record carries its value under its
/// `name`: an attribute of the record, a state that the server computes from it, or a column of a
/// related record. It shows as text, or as a badge, a number in the viewer's locale and a timestamp
/// as a date, as a [`TextColumn`](super::TextColumn) does. A list shows its items, separated by
/// commas or one per line.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// How many characters show before the text is cut, with the whole text on hover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// How many lines the text shows before it is cut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_clamp: Option<u8>,
    /// Whether a button copies the value to the clipboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub copyable: bool,
    /// Whether the value shows as a badge.
    #[serde(default, skip_serializing_if = "is_false")]
    pub badge: bool,
    /// The color of the values that `colors` doesn't name. A badge without one is gray.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// The colors of the values, which win over `color`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<ValueColor>,
    /// The text shown for each value, in place of the value.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<ValueLabel>,
    /// Shows a timestamp or a date in the viewer's locale and time zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<DateFormat>,
    /// Shows a number in the viewer's locale, or an amount of money in a currency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub numeric: Option<NumberFormat>,
    /// Text before the value, such as a currency sign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// Text after the value, such as a unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    /// An icon before the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// Whether a list shows one item per line, rather than separated by commas.
    #[serde(default, skip_serializing_if = "is_false")]
    pub list: bool,
    /// Whether a list's items show as bullet points, one per line.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bulleted: bool,
    /// How many items of a list show, followed by how many more there are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_list: Option<u32>,
}

builtin!(TextEntry);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::entry;
    use crate::tests::round_trip;
    use crate::{Alignment, BuiltinComponent, Operation};

    #[test]
    fn round_trips() {
        let created = round_trip(BuiltinComponent::TextEntry(TextEntry {
            entry: EntryBase {
                hidden_on: vec![Operation::Create],
                placeholder: Some("Not saved yet".into()),
                tooltip: Some("When it was saved first".into()),
                alignment: Some(Alignment::End),
                inline_label: true,
                should_open_url_in_new_tab: true,
                ..entry("created_at")
            },
            format: Some(DateFormat::Since),
            ..TextEntry::default()
        }));
        assert_eq!(
            created,
            json!({
                "component": "TextEntry",
                "name": "created_at",
                "label": "Label",
                "inlineLabel": true,
                "hiddenOn": ["create"],
                "placeholder": "Not saved yet",
                "tooltip": "When it was saved first",
                "alignment": "end",
                "shouldOpenUrlInNewTab": true,
                "format": "since",
            })
        );
    }

    #[test]
    fn a_badge_list_round_trips() {
        let tags = round_trip(BuiltinComponent::TextEntry(TextEntry {
            entry: entry("tags__name"),
            badge: true,
            color: Some(Color::Info),
            colors: vec![ValueColor {
                value: json!("rust"),
                color: Color::Warning,
            }],
            labels: vec![ValueLabel {
                value: json!("rust"),
                label: "Rust".into(),
            }],
            list: true,
            bulleted: true,
            limit_list: Some(3),
            copyable: true,
            ..TextEntry::default()
        }));
        assert_eq!((&tags["badge"], &tags["color"]), (&json!(true), &json!("info")));
        assert_eq!(tags["colors"], json!([{ "value": "rust", "color": "warning" }]));
        assert_eq!(tags["labels"], json!([{ "value": "rust", "label": "Rust" }]));
        assert_eq!(
            (&tags["list"], &tags["bulleted"], &tags["limitList"]),
            (&json!(true), &json!(true), &json!(3))
        );
        assert_eq!(tags["copyable"], json!(true));

        let cost = round_trip(BuiltinComponent::TextEntry(TextEntry {
            entry: entry("cost"),
            numeric: Some(NumberFormat {
                decimal_places: None,
                currency: Some("USD".into()),
                ..NumberFormat::default()
            }),
            prefix: Some("~".into()),
            suffix: Some(" total".into()),
            icon: Some(Icon::Eye),
            limit: Some(20),
            line_clamp: Some(2),
            ..TextEntry::default()
        }));
        assert_eq!(cost["numeric"], json!({ "currency": "USD" }));
        assert_eq!((&cost["prefix"], &cost["suffix"]), (&json!("~"), &json!(" total")));
        assert_eq!(
            (&cost["icon"], &cost["limit"], &cost["lineClamp"]),
            (&json!("eye"), &json!(20), &json!(2))
        );
    }
}
