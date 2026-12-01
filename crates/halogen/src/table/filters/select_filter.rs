use std::marker::PhantomData;

use crate::model_column::ModelColumn;
use crate::schema;
use crate::table::{Constraint, Filter, TableFilter, filter};

/// Filters on a column equal to the chosen value.
pub struct SelectFilter<M> {
    filter: Filter,
    model: PhantomData<fn() -> M>,
}

impl<M> SelectFilter<M> {
    pub fn make<C: ModelColumn<M>>(column: C) -> Self {
        Self {
            filter: Filter::new(column.name()),
            model: PhantomData,
        }
    }
}

filter!(SelectFilter);

impl<M: 'static> TableFilter<M> for SelectFilter<M> {
    fn to_schema(&self) -> schema::Filter {
        self.filter.to_schema("SelectFilter")
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    fn constraint(&self, value: &str) -> Option<Constraint> {
        Some(Constraint::Equals(self.filter.column(), value.into()))
    }
}
