use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};
use crate::Icon;

/// A date and time input, which a date picker is too. The wire carries an instant as an RFC 3339
/// string, or without a time, a calendar date as `YYYY-MM-DD`.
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
    }
}
