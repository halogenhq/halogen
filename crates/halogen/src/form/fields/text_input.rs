use std::marker::PhantomData;

use crate::form::{Field, field};
use crate::model_column::{ModelColumn, Text};
use crate::schema::{self, TextInputType};

/// A single-line text input, bound to a text column.
pub struct TextInput<M> {
    field: Field,
    input_type: Option<TextInputType>,
    nullable: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> TextInput<M> {
    pub fn make<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        Self {
            field: Field::new(column.name()),
            input_type: None,
            nullable: <C::Value as Text>::NULLABLE,
            model: PhantomData,
        }
    }

    /// Asks the browser for an email address.
    pub fn email(mut self) -> Self {
        self.input_type = Some(TextInputType::Email);
        self
    }

    /// Masks the input, and never fills it with the record's value. A blank password isn't written,
    /// so leaving it empty on the edit page keeps the current one.
    pub fn password(mut self) -> Self {
        self.input_type = Some(TextInputType::Password);
        self.field.dehydrate_when_filled();
        self
    }

    fn to_builtin(&self) -> schema::TextInput {
        schema::TextInput {
            field: self.field.base(),
            input_type: self.input_type,
            nullable: self.nullable,
        }
    }
}

field!(TextInput);
