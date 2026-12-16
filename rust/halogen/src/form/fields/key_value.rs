use std::collections::BTreeMap;
use std::marker::PhantomData;

use laravel::db::Json;
use serde_json::{Map, Value};

use crate::form::{Field, FormValue, field};
use crate::i18n::Label;
use crate::model_column::{ModelColumn, TextMap};
use crate::schema;

/// An editor of text by key, a row per key, bound to a `Json<BTreeMap<String, String>>` column or an
/// `Option` of one. The browser sends the pairs as a JSON object, and leaves out a row without a key.
/// It starts without any pair.
///
/// ```ignore
/// KeyValue::new(Meetup::details).key_label("Property").value_label("Value")
/// ```
pub struct KeyValue<M> {
    spec: KeyValueSpec,
    model: PhantomData<fn() -> M>,
}

struct KeyValueSpec {
    field: Field,
    key_label: Option<Label>,
    value_label: Option<Label>,
    key_placeholder: Option<Label>,
    value_placeholder: Option<Label>,
    without_adding: bool,
    without_deleting: bool,
    without_editing_keys: bool,
    without_editing_values: bool,
}

impl<M> std::fmt::Debug for KeyValue<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("KeyValue")
            .field("key_label", &self.spec.key_label)
            .field("value_label", &self.spec.value_label)
            .field("key_placeholder", &self.spec.key_placeholder)
            .field("value_placeholder", &self.spec.value_placeholder)
            .field("without_adding", &self.spec.without_adding)
            .field("without_deleting", &self.spec.without_deleting)
            .field("without_editing_keys", &self.spec.without_editing_keys)
            .field("without_editing_values", &self.spec.without_editing_values)
            .finish_non_exhaustive()
    }
}

impl<M> KeyValue<M> {
    /// A list of key-value pairs that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: TextMap,
    {
        let mut field = Field::of(&column, <C::Value as TextMap>::NULLABLE);
        field.set_json_schema(<Json<BTreeMap<String, String>> as FormValue>::json_schema);
        field.set_default(Value::Object(Map::new()));
        Self {
            spec: KeyValueSpec {
                field,
                key_label: None,
                value_label: None,
                key_placeholder: None,
                value_placeholder: None,
                without_adding: false,
                without_deleting: false,
                without_editing_keys: false,
                without_editing_values: false,
            },
            model: PhantomData,
        }
    }

    /// Heads the keys' column with `label`, rather than "Key".
    pub fn key_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.key_label = Some(label.into());
        self
    }

    /// Heads the values' column with `label`, rather than "Value".
    pub fn value_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.value_label = Some(label.into());
        self
    }

    /// Shows `placeholder` in an empty key.
    pub fn key_placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.spec.key_placeholder = Some(placeholder.into());
        self
    }

    /// Shows `placeholder` in an empty value.
    pub fn value_placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.spec.value_placeholder = Some(placeholder.into());
        self
    }

    /// Offers no button that adds a row, so the user edits the rows that are there.
    pub fn without_adding(mut self) -> Self {
        self.spec.without_adding = true;
        self
    }

    /// Offers no button that deletes a row.
    pub fn without_deleting(mut self) -> Self {
        self.spec.without_deleting = true;
        self
    }

    /// Shows the keys of the rows that are there as text the user can't change, as for a fixed set
    /// of properties whose values they fill in.
    pub fn without_editing_keys(mut self) -> Self {
        self.spec.without_editing_keys = true;
        self
    }

    /// Shows the values as text the user can't change.
    pub fn without_editing_values(mut self) -> Self {
        self.spec.without_editing_values = true;
        self
    }
}

impl KeyValueSpec {
    fn to_builtin(&self) -> schema::KeyValue {
        schema::KeyValue {
            field: self.field.base(),
            key_label: self.key_label.as_ref().map(Label::text),
            value_label: self.value_label.as_ref().map(Label::text),
            key_placeholder: self.key_placeholder.as_ref().map(Label::text),
            value_placeholder: self.value_placeholder.as_ref().map(Label::text),
            without_adding: self.without_adding,
            without_deleting: self.without_deleting,
            without_editing_keys: self.without_editing_keys,
            without_editing_values: self.without_editing_values,
        }
    }
}

field!(KeyValue, KeyValueSpec);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::FormComponentSpec;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_key_value_field_starts_without_pairs() {
        let details = KeyValue::new(Post::DETAILS)
            .key_label("Property")
            .value_placeholder("Its value");
        assert_eq!(
            serde_json::to_value(details.spec.to_schema()).unwrap(),
            json!({
                "component": "KeyValue",
                "name": "details",
                "label": "Details",
                "required": false,
                "default": {},
                "keyLabel": "Property",
                "valuePlaceholder": "Its value",
            })
        );
    }

    #[test]
    fn a_key_value_locks_what_the_user_may_change() {
        let fixed = KeyValue::new(Post::DETAILS)
            .without_adding()
            .without_deleting()
            .without_editing_keys()
            .without_editing_values();
        let schema = serde_json::to_value(fixed.spec.to_schema()).unwrap();
        for lock in [
            "withoutAdding",
            "withoutDeleting",
            "withoutEditingKeys",
            "withoutEditingValues",
        ] {
            assert_eq!(schema[lock], json!(true), "{lock}");
        }
    }
}
