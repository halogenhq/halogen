use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::FieldBase;

/// An on/off switch.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Toggle {
    #[serde(flatten)]
    pub field: FieldBase,
    /// Text shown beside the switch while it is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_label: Option<String>,
    /// Text shown beside the switch while it is off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off_label: Option<String>,
}

builtin!(Toggle);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let active = round_trip(BuiltinComponent::Toggle(Toggle {
            field: FieldBase {
                default: Some(json!(true)),
                ..field("active")
            },
            on_label: Some("Live".into()),
            off_label: None,
        }));
        assert_eq!(active["component"], json!("Toggle"));
        assert_eq!(active["default"], json!(true));
        assert_eq!(active["onLabel"], json!("Live"));
        assert!(active.get("offLabel").is_none());
    }
}
