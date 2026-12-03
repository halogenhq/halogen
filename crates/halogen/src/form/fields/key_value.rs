use std::marker::PhantomData;

use serde_json::{Map, Value};

use crate::form::{Field, field};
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
    field: Field,
    key_label: Option<String>,
    value_label: Option<String>,
    key_placeholder: Option<String>,
    value_placeholder: Option<String>,
    model: PhantomData<fn() -> M>,
}

impl<M> KeyValue<M> {
    /// A list of key-value pairs that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: TextMap,
    {
        let mut field = Field::new(column.name(), <C::Value as TextMap>::NULLABLE);
        field.set_default(Value::Object(Map::new()));
        Self {
            field,
            key_label: None,
            value_label: None,
            key_placeholder: None,
            value_placeholder: None,
            model: PhantomData,
        }
    }

    /// Heads the keys' column with `label`, rather than "Key".
    pub fn key_label(mut self, label: impl Into<String>) -> Self {
        self.key_label = Some(label.into());
        self
    }

    /// Heads the values' column with `label`, rather than "Value".
    pub fn value_label(mut self, label: impl Into<String>) -> Self {
        self.value_label = Some(label.into());
        self
    }

    /// Shows `placeholder` in an empty key.
    pub fn key_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.key_placeholder = Some(placeholder.into());
        self
    }

    /// Shows `placeholder` in an empty value.
    pub fn value_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.value_placeholder = Some(placeholder.into());
        self
    }

    fn to_builtin(&self) -> schema::KeyValue {
        schema::KeyValue {
            field: self.field.base(),
            key_label: self.key_label.clone(),
            value_label: self.value_label.clone(),
            key_placeholder: self.key_placeholder.clone(),
            value_placeholder: self.value_placeholder.clone(),
        }
    }
}

field!(KeyValue);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::FormComponent;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_key_value_field_starts_without_pairs() {
        let details = KeyValue::new(Post::DETAILS)
            .key_label("Property")
            .value_placeholder("Its value");
        assert_eq!(
            serde_json::to_value(FormComponent::<Post>::to_schema(&details)).unwrap(),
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
}
