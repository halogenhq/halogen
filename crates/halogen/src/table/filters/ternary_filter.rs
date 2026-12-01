use std::marker::PhantomData;

use crate::model_column::{ModelColumn, Ternary};
use crate::schema;
use crate::table::{Constraint, Filter, TableFilter, filter};

/// Filters on yes, no or either: a `bool` or `Option<bool>` column on its value, or another nullable
/// column on whether it is set.
pub struct TernaryFilter<M> {
    filter: Filter,
    checks_null: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> TernaryFilter<M> {
    pub fn make<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Ternary,
    {
        Self {
            filter: Filter::new(column.name()),
            checks_null: <C::Value as Ternary>::should_check_null(),
            model: PhantomData,
        }
    }
}

filter!(TernaryFilter);

impl<M: 'static> TableFilter<M> for TernaryFilter<M> {
    fn to_schema(&self) -> schema::Filter {
        self.filter.to_schema("TernaryFilter")
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    fn constraint(&self, value: &str) -> Option<Constraint> {
        let column = self.filter.column();
        let value = match value {
            "1" | "true" => true,
            "0" | "false" => false,
            _ => return None,
        };
        Some(match (self.checks_null, value) {
            (true, true) => Constraint::IsNotNull(column),
            (true, false) => Constraint::IsNull(column),
            (false, value) => Constraint::Equals(column, value.into()),
        })
    }
}
