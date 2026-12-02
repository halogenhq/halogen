use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::FieldBase;

/// A calendar date input. The wire carries the date as `YYYY-MM-DD`, which no time zone shifts.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DatePicker {
    #[serde(flatten)]
    pub field: FieldBase,
    /// The earliest date the input accepts, as `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_date: Option<String>,
    /// The latest date the input accepts, as `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_date: Option<String>,
}

builtin!(DatePicker);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let on = round_trip(BuiltinComponent::DatePicker(DatePicker {
            field: field("on"),
            min_date: Some("2026-01-01".into()),
            max_date: None,
        }));
        assert_eq!(on["component"], json!("DatePicker"));
        assert_eq!(on["minDate"], json!("2026-01-01"));
        assert!(on.get("maxDate").is_none());
    }
}
