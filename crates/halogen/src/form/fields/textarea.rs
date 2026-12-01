use std::marker::PhantomData;

use crate::form::{Field, field};
use crate::model_column::{ModelColumn, Text};
use crate::schema;

/// A multi-line text input, bound to a text column.
pub struct Textarea<M> {
    field: Field,
    nullable: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> Textarea<M> {
    pub fn make<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        Self {
            field: Field::new(column.name()),
            nullable: <C::Value as Text>::NULLABLE,
            model: PhantomData,
        }
    }

    fn to_builtin(&self) -> schema::Textarea {
        schema::Textarea {
            field: self.field.base(),
            nullable: self.nullable,
        }
    }
}

field!(Textarea);
