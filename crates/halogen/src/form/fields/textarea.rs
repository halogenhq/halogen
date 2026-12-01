use std::marker::PhantomData;

use crate::form::{Field, field};
use crate::model_column::{ModelColumn, Text};

/// A multi-line text input, bound to a text column.
pub struct Textarea<M> {
    field: Field,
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
            model: PhantomData,
        }
    }
}

field!(Textarea, "Textarea");
