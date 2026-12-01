use std::marker::PhantomData;

use crate::model_column::ModelColumn;
use crate::table::{Column, column};

/// Shows a column's value as a badge.
pub struct BadgeColumn<M> {
    column: Column,
    model: PhantomData<fn() -> M>,
}

impl<M> BadgeColumn<M> {
    pub fn make<C: ModelColumn<M>>(column: C) -> Self {
        Self {
            column: Column::new(column.name()),
            model: PhantomData,
        }
    }
}

column!(BadgeColumn, "BadgeColumn");
