use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A time of day input: a time input of segments for the hours, the minutes and the seconds, a list
/// of the times its steps allow, or with `native`, the browser's own input. The wire carries the time
/// as `HH:MM:SS`, or `HH:MM` without seconds, which no time zone shifts. An empty input sends `null`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TimePicker {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the input picks hours and minutes only, without seconds.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_seconds: bool,
    /// Whether the input is the browser's own time input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub native: bool,
    /// The earliest time the input accepts, as `HH:MM:SS`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_time: Option<String>,
    /// The latest time the input accepts, as `HH:MM:SS`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_time: Option<String>,
    /// The step of the minutes: the time's minute is a multiple of it, and the input lists only the
    /// times it allows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes_step: Option<u8>,
}

builtin!(TimePicker);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let opens = round_trip(BuiltinComponent::TimePicker(TimePicker {
            field: field("opens_at"),
            ..TimePicker::default()
        }));
        assert_eq!(opens["component"], json!("TimePicker"));
        for absent in ["withoutSeconds", "native", "minTime", "maxTime", "minutesStep"] {
            assert!(opens.get(absent).is_none(), "{absent}");
        }
        let closes = round_trip(BuiltinComponent::TimePicker(TimePicker {
            field: field("closes_at"),
            without_seconds: true,
            native: true,
            min_time: Some("09:00:00".into()),
            max_time: Some("18:00:00".into()),
            minutes_step: Some(5),
        }));
        assert_eq!(closes["withoutSeconds"], json!(true));
        assert_eq!(closes["native"], json!(true));
        assert_eq!(
            (&closes["minTime"], &closes["maxTime"]),
            (&json!("09:00:00"), &json!("18:00:00"))
        );
        assert_eq!(closes["minutesStep"], json!(5));
    }
}
