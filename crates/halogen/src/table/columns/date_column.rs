use std::marker::PhantomData;

use crate::model_column::{DateTime, ModelColumn};
use crate::table::{Column, column};

/// Shows a `Timestamp` or `Option<Timestamp>` column as a date and time.
pub struct DateColumn<M> {
    column: Column,
    model: PhantomData<fn() -> M>,
}

impl<M> DateColumn<M> {
    pub fn make<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: DateTime,
    {
        Self {
            column: Column::new(column.name()),
            model: PhantomData,
        }
    }
}

column!(DateColumn, "DateColumn");
