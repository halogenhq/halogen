use std::marker::PhantomData;

use crate::schema;
use crate::table::{Constraint, Filter, FilterValue, TableFilter, filter};

/// Which of the records in the trash a list shows beside the others, as a [`TrashedFilter`] asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trashed {
    /// The records in the trash too.
    With,
    /// The records in the trash alone.
    Only,
}

/// Lists the records in the trash of a resource that [soft-deletes](crate::SoftDeletes) its records:
/// without them, which the list does until the user chooses, with them, or only them. It is named
/// `trashed` and labelled "Deleted records", and draws as a ternary filter whose choices are "Without
/// deleted records", "With deleted records" and "Only deleted records".
///
/// ```ignore
/// table.filters((TrashedFilter::new(),))
/// ```
///
/// A resource that doesn't soft-delete its records refuses it at boot.
pub struct TrashedFilter<M> {
    filter: Filter,
    model: PhantomData<fn() -> M>,
}

impl<M> TrashedFilter<M> {
    /// The filter of the records in the trash.
    pub fn new() -> Self {
        let mut filter = Filter::columns("trashed");
        filter.set_label("Deleted records".into());
        filter.prop("placeholder", "Without deleted records");
        filter.prop("trueLabel", "With deleted records");
        filter.prop("falseLabel", "Only deleted records");
        Self {
            filter,
            model: PhantomData,
        }
    }
}

impl<M> Default for TrashedFilter<M> {
    fn default() -> Self {
        Self::new()
    }
}

filter!(TrashedFilter);

impl<M: 'static> TableFilter<M> for TrashedFilter<M> {
    fn to_schema(&self) -> schema::Filter {
        self.filter.to_schema("TernaryFilter")
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        match value.as_str()? {
            "1" | "true" => Some(Constraint::Trashed(Trashed::With)),
            "0" | "false" => Some(Constraint::Trashed(Trashed::Only)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn it_draws_as_a_ternary_filter_named_trashed() {
        assert_eq!(
            serde_json::to_value(TrashedFilter::<Post>::new().to_schema()).unwrap(),
            json!({
                "component": "TernaryFilter",
                "name": "trashed",
                "label": "Deleted records",
                "placeholder": "Without deleted records",
                "trueLabel": "With deleted records",
                "falseLabel": "Only deleted records",
            })
        );
    }

    #[test]
    fn it_lists_the_trash_with_the_other_records_or_alone() {
        let filter = TrashedFilter::<Post>::new();
        assert_eq!(filter.constraint(&"1".into()), Some(Constraint::Trashed(Trashed::With)));
        assert_eq!(filter.constraint(&"0".into()), Some(Constraint::Trashed(Trashed::Only)));
        for value in ["", "2", "with"] {
            assert_eq!(filter.constraint(&value.into()), None, "{value:?}");
        }
        assert_eq!(filter.blank_constraint(), None);
    }
}
