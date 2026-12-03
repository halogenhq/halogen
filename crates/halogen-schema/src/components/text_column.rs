use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnBase, ValueColor, ValueLabel, is_false};
use crate::{Color, Icon};

/// A column that shows its value as text, or as a badge, a number in the viewer's locale and a
/// timestamp as a date. A list shows its items, separated by commas or one per line.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// How many characters show before the text is cut, with the whole text on hover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Whether a button copies the value to the clipboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub copyable: bool,
    /// Whether the value shows as a badge.
    #[serde(default, skip_serializing_if = "is_false")]
    pub badge: bool,
    /// The color of the values that `colors` doesn't name. A badge without one is gray.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// The colors of the cells by their value, which win over `color`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<ValueColor>,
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
    /// The text shown for each value, in place of the value.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<ValueLabel>,
    /// The text shown, muted, for a missing value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// The value shown for a missing value, formatted as any other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    /// The record's attribute shown, smaller, below the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// An icon before the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// Whether long text wraps onto more lines, rather than staying on one.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
    /// How many lines wrapped text shows before it is cut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_clamp: Option<u8>,
    /// Whether a list shows one item per line, rather than separated by commas.
    #[serde(default, skip_serializing_if = "is_false")]
    pub list: bool,
    /// How many items of a list show, followed by how many more there are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_list: Option<u32>,
    /// Text shown on hover or focus of a cell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
}

builtin_column!(TextColumn);

/// How a [`TextColumn`] shows a timestamp or a date.
///
/// No variant is named `Date`, `DateTime` or `Time`: compiler errors would then spell the host's
/// `civil::Date` and Halogen's `DateTime` bound by their full paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub enum DateFormat {
    /// The date without the time, as in "Mar 4, 2026".
    #[serde(rename = "date")]
    DateOnly,
    /// The date and the time, as in "Mar 4, 2026, 2:30 PM".
    #[serde(rename = "dateTime")]
    DateAndTime,
    /// The time without the date, as in "2:30 PM".
    #[serde(rename = "time")]
    TimeOnly,
    /// How long ago the moment was, or how far ahead it is, as in "3 days ago".
    #[serde(rename = "since")]
    Since,
}

/// How a [`TextColumn`] shows a number, with the browser's `Intl.NumberFormat`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct NumberFormat {
    /// How many digits follow the decimal separator. It defaults to the locale's, or to the
    /// currency's for money.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimal_places: Option<u8>,
    /// The ISO 4217 code of the currency of an amount of money, as in `"EUR"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::column::column;
    use crate::tests::round_trip;
    use crate::{BuiltinColumn, Column};

    #[test]
    fn round_trips_and_converts_into_an_open_column() {
        let status = round_trip(BuiltinColumn::TextColumn(TextColumn {
            column: column("status"),
            badge: true,
            color: Some(Color::Gray),
            colors: vec![ValueColor {
                value: json!("published"),
                color: Color::Success,
            }],
            ..TextColumn::default()
        }));
        assert_eq!(status["component"], json!("TextColumn"));
        assert_eq!(status["badge"], json!(true));
        assert_eq!(status["color"], json!("gray"));
        assert_eq!(status["colors"], json!([{ "value": "published", "color": "success" }]));
        for absent in [
            "limit", "copyable", "format", "numeric", "labels", "default", "list", "tooltip",
        ] {
            assert!(status.get(absent).is_none(), "{absent}");
        }

        let created_at = Column::from(TextColumn {
            column: column("created_at"),
            format: Some(DateFormat::DateAndTime),
            ..TextColumn::default()
        });
        assert_eq!(created_at.component, "TextColumn");
        assert_eq!(created_at.name, "created_at");
        assert_eq!(
            created_at.props,
            json!({ "format": "dateTime" }).as_object().unwrap().clone()
        );
    }

    #[test]
    fn formats_round_trip() {
        let price = round_trip(BuiltinColumn::TextColumn(TextColumn {
            column: column("price"),
            numeric: Some(NumberFormat {
                decimal_places: Some(2),
                currency: Some("EUR".into()),
            }),
            labels: vec![ValueLabel {
                value: json!(0),
                label: "Free".into(),
            }],
            default: Some(json!(0)),
            line_clamp: Some(2),
            limit_list: Some(3),
            ..TextColumn::default()
        }));
        assert_eq!(price["numeric"], json!({ "decimalPlaces": 2, "currency": "EUR" }));
        assert_eq!(price["labels"], json!([{ "value": 0, "label": "Free" }]));
        assert_eq!((&price["default"], &price["lineClamp"]), (&json!(0), &json!(2)));
        assert_eq!(price["limitList"], json!(3));
    }
}
