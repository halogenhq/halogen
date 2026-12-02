use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A date and time input, which a date picker is too. The wire carries an instant as an RFC 3339
/// string, or without a time, a calendar date as `YYYY-MM-DD`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DateTimePicker {
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the input picks a date only. Its value is then the date itself, which no time zone
    /// shifts.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_time: bool,
    /// The earliest date the input accepts, as `YYYY-MM-DD`. An instant's date is its date in UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_date: Option<String>,
    /// The latest date the input accepts, as `YYYY-MM-DD`. An instant's date is its date in UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_date: Option<String>,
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
        for absent in ["withoutTime", "minDate", "maxDate"] {
            assert!(at.get(absent).is_none(), "{absent}");
        }
        let on = round_trip(BuiltinComponent::DateTimePicker(DateTimePicker {
            field: field("on"),
            without_time: true,
            min_date: Some("2026-01-01".into()),
            max_date: None,
        }));
        assert_eq!(on["withoutTime"], json!(true));
        assert_eq!(on["minDate"], json!("2026-01-01"));
        assert!(on.get("maxDate").is_none());
    }
}
