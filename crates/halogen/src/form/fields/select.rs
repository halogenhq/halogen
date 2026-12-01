use std::marker::PhantomData;

use crate::form::{Field, field};
use crate::model_column::ModelColumn;

/// A choice among options, bound to any column.
pub struct Select<M> {
    pub(super) field: Field,
    pub(super) model: PhantomData<fn() -> M>,
}

impl<M> Select<M> {
    pub fn make<C: ModelColumn<M>>(column: C) -> Self {
        Self {
            field: Field::new(column.name()),
            model: PhantomData,
        }
    }
}

field!(Select, "Select");
