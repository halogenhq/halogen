use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::FieldBase;
use super::repeater::{allowed, is_allowed};

/// An editor of pairs of text, one row per key. The wire carries them as a JSON object of strings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct KeyValue {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The heading of the keys' column. The renderer's default is the catalog's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_label: Option<String>,
    /// The heading of the values' column. The renderer's default is the catalog's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_label: Option<String>,
    /// Text shown in an empty key input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_placeholder: Option<String>,
    /// Text shown in an empty value input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_placeholder: Option<String>,
    /// Whether the user may add rows.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub addable: bool,
    /// Whether the user may delete rows.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub deletable: bool,
    /// Whether the user may change the keys of the rows that are there.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub editable_keys: bool,
    /// Whether the user may change the values.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub editable_values: bool,
}

impl Default for KeyValue {
    fn default() -> Self {
        Self {
            field: FieldBase::default(),
            key_label: None,
            value_label: None,
            key_placeholder: None,
            value_placeholder: None,
            addable: true,
            deletable: true,
            editable_keys: true,
            editable_values: true,
        }
    }
}

builtin!(KeyValue);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let details = round_trip(BuiltinComponent::KeyValue(KeyValue {
            field: field("details"),
            key_label: Some("Property".into()),
            value_placeholder: Some("Its value".into()),
            ..KeyValue::default()
        }));
        assert_eq!(details["component"], json!("KeyValue"));
        assert_eq!(details["keyLabel"], json!("Property"));
        assert_eq!(details["valuePlaceholder"], json!("Its value"));
        for absent in [
            "valueLabel",
            "keyPlaceholder",
            "addable",
            "deletable",
            "editableKeys",
            "editableValues",
        ] {
            assert!(details.get(absent).is_none(), "{absent}");
        }
    }

    #[test]
    fn round_trips_its_locks() {
        let details = round_trip(BuiltinComponent::KeyValue(KeyValue {
            field: field("details"),
            addable: false,
            deletable: false,
            editable_keys: false,
            editable_values: false,
            ..KeyValue::default()
        }));
        for locked in ["addable", "deletable", "editableKeys", "editableValues"] {
            assert_eq!(details[locked], json!(false), "{locked}");
        }
    }
}
