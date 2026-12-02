use std::marker::PhantomData;

use crate::form::{Field, field};
use crate::model_column::{DateTime, ModelColumn};
use crate::schema;

/// A date and time input, bound to a `Timestamp` or `Option<Timestamp>` column. The browser shows
/// the instant in its own time zone, which it names next to the input, and sends it back as an
/// RFC 3339 string in UTC, or `null` when the input is empty.
pub struct DateTimePicker<M> {
    field: Field,
    model: PhantomData<fn() -> M>,
}

impl<M> DateTimePicker<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: DateTime,
    {
        Self {
            field: Field::new(column.name(), <C::Value as DateTime>::NULLABLE),
            model: PhantomData,
        }
    }

    fn to_builtin(&self) -> schema::DateTimePicker {
        schema::DateTimePicker {
            field: self.field.base(),
        }
    }
}

field!(DateTimePicker);
