use std::marker::PhantomData;

use crate::form::rules::text_rules;
use crate::form::{Field, field};
use crate::model_column::{ModelColumn, Text};
use crate::schema;

/// A multi-line text input, bound to a text column.
pub struct Textarea<M> {
    field: Field,
    model: PhantomData<fn() -> M>,
}

impl<M> Textarea<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        Self {
            field: Field::new(column.name(), <C::Value as Text>::NULLABLE),
            model: PhantomData,
        }
    }

    /// Sets the value the create page starts with, which a create also writes when the input leaves
    /// the field out. A required column needs one, unless the field is required on create.
    pub fn default(mut self, value: impl Into<String>) -> Self {
        self.field.set_default(value.into().into());
        self
    }

    fn to_builtin(&self) -> schema::Textarea {
        let rules = self.field.field_rules();
        schema::Textarea {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            max_length: rules.max_length_hint(),
            min_length: rules.min_length_hint(),
        }
    }
}

field!(Textarea);
text_rules!(Textarea);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::FormComponent;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_textarea_sends_its_length_hints_and_whether_the_column_is_nullable() {
        let body = Textarea::new(Post::BODY)
            .min_length(3)
            .max_length(5_000)
            .placeholder("Say something");
        assert_eq!(
            serde_json::to_value(FormComponent::<Post>::to_schema(&body)).unwrap(),
            json!({
                "component": "Textarea",
                "name": "body",
                "label": "Body",
                "required": false,
                "placeholder": "Say something",
                "nullable": true,
                "maxLength": 5_000,
                "minLength": 3,
            })
        );

        let title = Textarea::new(Post::TITLE).default("Untitled");
        assert!(!title.field.is_nullable());
        assert_eq!(title.field.default_value(), Some(&json!("Untitled")));
    }
}
