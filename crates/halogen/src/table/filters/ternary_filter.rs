use std::marker::PhantomData;

use crate::model_column::{ModelColumn, Ternary};
use crate::schema;
use crate::table::{Constraint, Filter, FilterValue, TableFilter, filter};

/// Filters on yes, no or either: a `bool` or `Option<bool>` column on its value, or another nullable
/// column on whether it is set.
///
/// ```ignore
/// TernaryFilter::new(User::email_verified_at)
///     .name("verified")
///     .placeholder("All users")
///     .true_label("Verified")
///     .false_label("Not verified")
/// ```
pub struct TernaryFilter<M> {
    filter: Filter,
    checks_null: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> TernaryFilter<M> {
    /// A filter of yes, no or either on `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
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

    /// Sets the label of the choice that doesn't filter. The renderer says "All" without one.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.filter.prop("placeholder", placeholder.into());
        self
    }

    /// Sets the label of the choice that keeps `true`, or set, values. The renderer says "Yes"
    /// without one.
    pub fn true_label(mut self, label: impl Into<String>) -> Self {
        self.filter.prop("trueLabel", label.into());
        self
    }

    /// Sets the label of the choice that keeps `false`, or null, values. The renderer says "No"
    /// without one.
    pub fn false_label(mut self, label: impl Into<String>) -> Self {
        self.filter.prop("falseLabel", label.into());
        self
    }

    /// Keeps the `true`, or set, values while the query string sets none of the table's filters, as
    /// when the list first opens, or the `false`, or null, ones with `default(false)`.
    pub fn default(mut self, value: bool) -> Self {
        self.filter.prop("default", if value { "1" } else { "0" });
        self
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

    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        let column = self.filter.column()?;
        let value = match value.as_str()? {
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn labels_are_props() {
        let filter = TernaryFilter::<Post>::new(Post::PUBLISHED_AT)
            .name("scheduled")
            .placeholder("Any post")
            .true_label("Scheduled")
            .false_label("Draft")
            .default(false);
        assert_eq!(
            serde_json::to_value(filter.to_schema()).unwrap(),
            json!({
                "component": "TernaryFilter",
                "name": "scheduled",
                "label": "Scheduled",
                "placeholder": "Any post",
                "trueLabel": "Scheduled",
                "falseLabel": "Draft",
                "default": "0",
            })
        );
    }

    #[test]
    fn values_other_than_yes_and_no_are_ignored() {
        let filter = TernaryFilter::<Post>::new(Post::PUBLISHED);
        assert_eq!(
            filter.constraint(&"false".into()),
            Some(Constraint::Equals("published", json!(false)))
        );
        for value in ["", "2", "yes", "TRUE"] {
            assert_eq!(filter.constraint(&value.into()), None, "{value:?}");
        }
        assert_eq!(filter.constraint(&["1"].into()), None);
    }
}
