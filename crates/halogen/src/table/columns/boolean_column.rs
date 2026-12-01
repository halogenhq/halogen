use std::marker::PhantomData;

use crate::model_column::{Boolean, ModelColumn};
use crate::table::{Column, column};

/// Shows a `bool` column as an icon.
pub struct BooleanColumn<M> {
    column: Column,
    model: PhantomData<fn() -> M>,
}

impl<M> BooleanColumn<M> {
    pub fn make<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Boolean,
    {
        Self {
            column: Column::new(column.name()),
            model: PhantomData,
        }
    }
}

column!(BooleanColumn, "BooleanColumn");
