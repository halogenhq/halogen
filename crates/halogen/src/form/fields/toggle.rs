use std::marker::PhantomData;

use crate::form::{Field, field};
use crate::model_column::{Boolean, ModelColumn};
use crate::schema;

/// An on/off switch, bound to a `bool` column.
pub struct Toggle<M> {
    field: Field,
    model: PhantomData<fn() -> M>,
}

impl<M> Toggle<M> {
    pub fn make<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Boolean,
    {
        Self {
            field: Field::new(column.name()),
            model: PhantomData,
        }
    }

    fn to_builtin(&self) -> schema::Toggle {
        schema::Toggle {
            field: self.field.base(),
        }
    }
}

field!(Toggle);
