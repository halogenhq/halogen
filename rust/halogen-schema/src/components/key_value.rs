use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};

/// An editor of pairs of text, one row per key. The wire carries them as a JSON object of strings, or as a
/// list of `[key, value]` pairs in their order where the field is `reorderable`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyValue {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The heading of the keys' column. The renderer's default is the catalog's.
    pub key_label: Option<String>,
    /// The heading of the values' column. The renderer's default is the catalog's.
    pub value_label: Option<String>,
    /// Text shown in an empty key input.
    pub key_placeholder: Option<String>,
    /// Text shown in an empty value input.
    pub value_placeholder: Option<String>,
    /// Whether the pairs keep the order that the user gives them, by dragging a row's handle or with the
    /// keyboard, as a column that holds a list of pairs does. The value is then a list of `[key, value]`
    /// pairs rather than an object.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reorderable: bool,
    /// Whether the handle alone moves a row, without the buttons that move it up and down.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_reordering_buttons: bool,
    /// Prevents adding to the list.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_adding: bool,
    /// Prevents deleting from the list.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_deleting: bool,
    /// Locks the keys of existing rows.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_editing_keys: bool,
    /// Locks row values.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_editing_values: bool,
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
            "reorderable",
            "withoutReorderingButtons",
            "withoutAdding",
            "withoutDeleting",
            "withoutEditingKeys",
            "withoutEditingValues",
        ] {
            assert!(details.get(absent).is_none(), "{absent}");
        }
    }

    #[test]
    fn round_trips_reorderable_pairs() {
        let links = round_trip(BuiltinComponent::KeyValue(KeyValue {
            field: field("links"),
            reorderable: true,
            without_reordering_buttons: true,
            ..KeyValue::default()
        }));
        assert_eq!(links["reorderable"], json!(true));
        assert_eq!(links["withoutReorderingButtons"], json!(true));
    }

    #[test]
    fn round_trips_its_locks() {
        let details = round_trip(BuiltinComponent::KeyValue(KeyValue {
            field: field("details"),
            without_adding: true,
            without_deleting: true,
            without_editing_keys: true,
            without_editing_values: true,
            ..KeyValue::default()
        }));
        for locked in [
            "withoutAdding",
            "withoutDeleting",
            "withoutEditingKeys",
            "withoutEditingValues",
        ] {
            assert_eq!(details[locked], json!(true), "{locked}");
        }
    }
}
