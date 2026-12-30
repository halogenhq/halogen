use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};
use crate::Icon;

/// A date and time input, which a date picker is too: a text input of the date with a calendar in a
/// popup, and an input of the time, or with `native`, the browser's own input. The wire carries an
/// instant as an RFC 3339 string, or without a time, a calendar date as `YYYY-MM-DD`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DateTimePicker {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the input picks a date only. Its value is then the date itself, which no time zone
    /// shifts.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_time: bool,
    /// Whether the input picks a wall time, a date and a time of day that no time zone shifts. Its
    /// value is then `YYYY-MM-DDTHH:MM:SS`, without an offset, and the input names no time zone.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_timezone: bool,
    /// The earliest date the input accepts, as `YYYY-MM-DD`. An instant's date is its date in UTC.
    pub min_date: Option<String>,
    /// The latest date the input accepts, as `YYYY-MM-DD`. An instant's date is its date in UTC.
    pub max_date: Option<String>,
    /// Whether the input picks hours and minutes only, without seconds.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_seconds: bool,
    /// The IANA time zone, such as `Asia/Ho_Chi_Minh`, that the input shows an instant in, rather
    /// than the browser's. The wire still carries the instant in UTC.
    pub timezone: Option<String>,
    /// The icon before the input.
    pub prefix_icon: Option<Icon>,
    /// The icon after the input.
    pub suffix_icon: Option<Icon>,
    /// How wide the date's input is at most, a CSS length that fits a date rather than the whole
    /// column: `10rem`, or `11rem` with a suffix icon. A narrower container narrows it.
    #[serde(default)]
    pub input_width: String,
    /// Whether the input is the browser's own date and time input rather than the calendar.
    #[serde(default, skip_serializing_if = "is_false")]
    pub native: bool,
    /// The day the calendar's weeks start on, from 0 for Sunday to 6 for Saturday, or the locale's.
    pub first_day_of_week: Option<u8>,
    /// The dates that can't be picked, as `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_dates: Vec<String>,
    /// The step of the minutes: the time's minute is a multiple of it.
    pub minutes_step: Option<u8>,
}

builtin!(DateTimePicker);
