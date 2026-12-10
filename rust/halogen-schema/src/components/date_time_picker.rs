use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};
use crate::Icon;

/// A date and time input, which a date picker is too: a text input of the date with a calendar in a
/// popup, and an input of the time, or with `native`, the browser's own input. The wire carries an
/// instant as an RFC 3339 string, or without a time, a calendar date as `YYYY-MM-DD`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_date: Option<String>,
    /// The latest date the input accepts, as `YYYY-MM-DD`. An instant's date is its date in UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_date: Option<String>,
    /// Whether the input picks hours and minutes only, without seconds.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_seconds: bool,
    /// The IANA time zone, such as `Asia/Ho_Chi_Minh`, that the input shows an instant in, rather
    /// than the browser's. The wire still carries the instant in UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// The icon before the input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix_icon: Option<Icon>,
    /// The icon after the input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix_icon: Option<Icon>,
    /// How wide the date's input is at most, a CSS length that fits a date rather than the whole
    /// column: `10rem`, or `11rem` with a suffix icon. A narrower container narrows it.
    #[serde(default)]
    pub input_width: String,
    /// Whether the input is the browser's own date and time input rather than the calendar.
    #[serde(default, skip_serializing_if = "is_false")]
    pub native: bool,
    /// The day the calendar's weeks start on, from 0 for Sunday to 6 for Saturday, or the locale's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_day_of_week: Option<u8>,
    /// The dates that can't be picked, as `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_dates: Vec<String>,
    /// The step of the hours: the time's hour is a multiple of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours_step: Option<u8>,
    /// The step of the minutes: the time's minute is a multiple of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes_step: Option<u8>,
    /// The step of the seconds: the time's second is a multiple of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds_step: Option<u8>,
    /// Whether picking a date closes the calendar, which it does unless this is `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub close_on_date_selection: Option<bool>,
    /// The date the calendar opens on while the input is empty, as `YYYY-MM-DD`, rather than today.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_focused_date: Option<String>,
}

builtin!(DateTimePicker);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let at = round_trip(BuiltinComponent::DateTimePicker(DateTimePicker {
            field: field("at"),
            ..DateTimePicker::default()
        }));
        assert_eq!(at["component"], json!("DateTimePicker"));
        for absent in [
            "withoutTime",
            "withoutTimezone",
            "minDate",
            "maxDate",
            "withoutSeconds",
            "timezone",
            "prefixIcon",
            "suffixIcon",
            "native",
            "firstDayOfWeek",
            "disabledDates",
            "hoursStep",
            "minutesStep",
            "secondsStep",
            "closeOnDateSelection",
            "defaultFocusedDate",
        ] {
            assert!(at.get(absent).is_none(), "{absent}");
        }
        let on = round_trip(BuiltinComponent::DateTimePicker(DateTimePicker {
            field: field("on"),
            without_time: true,
            min_date: Some("2026-01-01".into()),
            ..DateTimePicker::default()
        }));
        assert_eq!(on["withoutTime"], json!(true));
        assert_eq!(on["minDate"], json!("2026-01-01"));
        assert!(on.get("maxDate").is_none());
        let at = round_trip(BuiltinComponent::DateTimePicker(DateTimePicker {
            field: field("at"),
            without_seconds: true,
            timezone: Some("Asia/Ho_Chi_Minh".into()),
            suffix_icon: Some(Icon::Calendar),
            ..DateTimePicker::default()
        }));
        assert_eq!(at["withoutSeconds"], json!(true));
        assert_eq!(at["timezone"], json!("Asia/Ho_Chi_Minh"));
        assert_eq!(at["suffixIcon"], json!("calendar"));
        let wall = round_trip(BuiltinComponent::DateTimePicker(DateTimePicker {
            field: field("remind_at"),
            without_timezone: true,
            ..DateTimePicker::default()
        }));
        assert_eq!(wall["withoutTimezone"], json!(true));
        let stepped = round_trip(BuiltinComponent::DateTimePicker(DateTimePicker {
            field: field("starts_at"),
            first_day_of_week: Some(1),
            disabled_dates: vec!["2026-12-25".into()],
            minutes_step: Some(15),
            close_on_date_selection: Some(false),
            default_focused_date: Some("2027-01-04".into()),
            ..DateTimePicker::default()
        }));
        assert_eq!(stepped["firstDayOfWeek"], json!(1));
        assert_eq!(stepped["disabledDates"], json!(["2026-12-25"]));
        assert_eq!(stepped["minutesStep"], json!(15));
        assert_eq!(stepped["closeOnDateSelection"], json!(false));
        assert_eq!(stepped["defaultFocusedDate"], json!("2027-01-04"));
        let native = round_trip(BuiltinComponent::DateTimePicker(DateTimePicker {
            field: field("at"),
            native: true,
            ..DateTimePicker::default()
        }));
        assert_eq!(native["native"], json!(true));
    }
}
