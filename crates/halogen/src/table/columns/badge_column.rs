use std::marker::PhantomData;

use crate::model_column::{ModelColumn, Searchable};
use crate::table::{Column, column};

/// Shows a column's value as a badge. `V` is the column's value type, which decides whether the
/// column is searchable.
pub struct BadgeColumn<M, V> {
    column: Column,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> BadgeColumn<M, V> {
    pub fn make<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self {
            column: Column::new(column.name()),
            model: PhantomData,
        }
    }

    /// Includes this column in the table's search.
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_searchable();
        self
    }
}

column!(BadgeColumn<V>, "BadgeColumn");
