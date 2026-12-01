use std::marker::PhantomData;

use crate::form::{Field, field};
use crate::model_column::{Boolean, ModelColumn};
use crate::schema;

/// An on/off switch, bound to a `bool` column. It starts off, so a create that leaves it out
/// writes `false`.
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
        let mut field = Field::new(column.name(), false);
        field.set_default(false.into());
        Self {
            field,
            model: PhantomData,
        }
    }

    /// Sets whether the switch starts on, which a create also writes when the input leaves it out.
    pub fn default(mut self, on: bool) -> Self {
        self.field.set_default(on.into());
        self
    }

    fn to_builtin(&self) -> schema::Toggle {
        schema::Toggle {
            field: self.field.base(),
        }
    }
}

field!(Toggle);
