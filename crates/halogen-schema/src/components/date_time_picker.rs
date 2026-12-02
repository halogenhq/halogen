use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A date and time input. The wire carries an instant as an RFC 3339 string, or without a time, a
/// calendar date as `YYYY-MM-DD`.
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
            without_time: false,
        }));
        assert_eq!(at["component"], json!("DateTimePicker"));
        assert!(at.get("withoutTime").is_none());
        let on = round_trip(BuiltinComponent::DateTimePicker(DateTimePicker {
            field: field("on"),
            without_time: true,
        }));
        assert_eq!(on["withoutTime"], json!(true));
    }
}
