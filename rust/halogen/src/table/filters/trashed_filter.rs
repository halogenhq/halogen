use std::marker::PhantomData;

use schemars::Schema;

use crate::form::json_schema::one_of;
use crate::schema;
use crate::table::{Constraint, Filter, FilterSpec, FilterValue, TableFilter, filter};

/// Which of the records in the trash a list shows beside the others, as a [`TrashedFilter`] asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trashed {
    /// The records in the trash too.
    With,
    /// The records in the trash alone.
    Only,
}

/// Lists the records in the trash of a resource that [soft-deletes](crate::SoftDeletes) its records:
/// without them, which the list does until the user chooses, with them, or only them, in the panel's
/// words. It is named `trashed`, which labels it unless `label` says otherwise.
///
/// ```ignore
/// table.filters((TrashedFilter::new(),))
/// ```
///
/// A resource that doesn't soft-delete its records refuses it at boot.
pub struct TrashedFilter<M> {
    spec: TrashedFilterSpec,
    model: PhantomData<fn() -> M>,
}

struct TrashedFilterSpec {
    filter: Filter,
}

impl<M> std::fmt::Debug for TrashedFilter<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("TrashedFilter").finish_non_exhaustive()
    }
}

impl<M> TrashedFilter<M> {
    /// The filter of the records in the trash.
    pub fn new() -> Self {
        Self {
            spec: TrashedFilterSpec {
                filter: Filter::columns("trashed"),
            },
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

impl FilterSpec for TrashedFilterSpec {
    fn to_schema(&self) -> schema::Filter {
        schema::TrashedFilter {
            filter: self.filter.base(),
        }
        .into()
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

    /// `true` or `false`, titled as the catalog's `en` words them.
    fn json_schema(&self) -> Schema {
        one_of([
            (true.into(), "With deleted records".to_owned()),
            (false.into(), "Only deleted records".to_owned()),
        ])
    }
}

impl<M: 'static> TableFilter<M> for TrashedFilter<M> {
    fn into_spec(self: Box<Self>) -> Box<dyn FilterSpec> {
        Box::new(self.spec)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn its_schema_names_it_trashed() {
        assert_eq!(
            serde_json::to_value(TrashedFilter::<Post>::new().spec.to_schema()).unwrap(),
            json!({ "component": "TrashedFilter", "name": "trashed", "label": "Trashed" })
        );
    }

    #[test]
    fn it_lists_the_trash_with_the_other_records_or_alone() {
        let filter = TrashedFilter::<Post>::new();
        assert_eq!(
            filter.spec.constraint(&"1".into()),
            Some(Constraint::Trashed(Trashed::With))
        );
        assert_eq!(
            filter.spec.constraint(&"0".into()),
            Some(Constraint::Trashed(Trashed::Only))
        );
        for value in ["", "2", "with"] {
            assert_eq!(filter.spec.constraint(&value.into()), None, "{value:?}");
        }
        assert_eq!(filter.spec.blank_constraint(), None);
    }
}
