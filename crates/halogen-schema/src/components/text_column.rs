use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnBase, ValueColor, is_false};
use crate::Color;

/// A column that shows its value as text, or as a badge, and a timestamp as a date.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextColumn {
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<ValueColor>,
    /// Shows a timestamp or a date in the viewer's locale and time zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<DateFormat>,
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
        for absent in ["limit", "copyable", "format"] {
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
}
