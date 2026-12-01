use std::marker::PhantomData;

use crate::form::{Field, field};
use crate::model_column::{ModelColumn, Text};

/// A single-line text input, bound to a text column.
pub struct TextInput<M> {
    field: Field,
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
            model: PhantomData,
        }
    }

    /// Asks the browser for an email address.
    pub fn email(mut self) -> Self {
        self.field.prop("type", "email");
        self
    }

    /// Masks the input, and never fills it with the record's value.
    pub fn password(mut self) -> Self {
        self.field.prop("type", "password");
        self
    }
}

field!(TextInput, "TextInput");
