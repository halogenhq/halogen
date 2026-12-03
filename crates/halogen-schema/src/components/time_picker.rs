use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A time of day input. The wire carries the time as `HH:MM:SS`, or `HH:MM` without seconds, which no
/// time zone shifts. An empty input sends `null`.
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
        assert!(opens.get("withoutSeconds").is_none());
        let closes = round_trip(BuiltinComponent::TimePicker(TimePicker {
            field: field("closes_at"),
            without_seconds: true,
        }));
        assert_eq!(closes["withoutSeconds"], json!(true));
    }
}
