use std::marker::PhantomData;

use schemars::Schema;

use crate::form::json_schema::one_of;
use crate::model_column::{ModelColumn, Ternary};
use crate::schema;
use crate::table::{Constraint, Filter, FilterValue, TableFilter, filter};

/// Filters on yes, no or either: a `bool` or `Option<bool>` column on its value, another nullable
/// column on whether it is set, or what the resource's `#[ternary(name)]` method makes of the choice.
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
    method: Option<&'static str>,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for TernaryFilter<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TernaryFilter")
            .field("checks_null", &self.checks_null)
            .field("method", &self.method)
            .finish_non_exhaustive()
    }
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
            method: None,
            model: PhantomData,
        }
    }

    /// A filter of yes, no or either that the resource's `#[ternary(name)]` method applies, which
    /// receives `Some(true)`, `Some(false)` or `None` for either, as a condition that no column
    /// holds: "Has comments" through the post's comments.
    ///
    /// ```ignore
    /// #[ternary("has_comments")]
    /// fn has_comments(query: Builder<Post>, user: &User, value: Option<bool>) -> Builder<Post> {
    ///     match value {
    ///         Some(true) => query.filter(Post::comments.exists()),
    ///         Some(false) => query.filter(!Post::comments.exists()),
    ///         None => query,
    ///     }
    /// }
    /// ```
    pub fn query(name: &'static str) -> Self {
        Self {
            filter: Filter::query(name),
            checks_null: false,
            method: Some(name),
            model: PhantomData,
        }
    }

    /// The resource's `#[ternary(name)]` method that applies the filter, if any.
    pub fn method(&self) -> Option<&'static str> {
        self.method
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
        let value = match value.as_str()? {
            "1" | "true" => true,
            "0" | "false" => false,
            _ => return None,
        };
        if let Some(method) = self.method {
            return Some(Constraint::TernaryQuery(method, Some(value)));
        }
        let column = self.filter.column()?;
        Some(match (self.checks_null, value) {
            (true, true) => Constraint::IsNotNull(column),
            (true, false) => Constraint::IsNull(column),
            (false, value) => Constraint::Equals(column, value.into()),
        })
    }

    fn blank_constraint(&self) -> Option<Constraint> {
        self.method.map(|method| Constraint::TernaryQuery(method, None))
    }

    fn ternary_method(&self) -> Option<&'static str> {
        self.method
    }

    /// `true` or `false`, titled by the labels that the filter sets.
    fn json_schema(&self) -> Schema {
        let label = |key| self.filter.prop_text(key).unwrap_or_default();
        one_of([(true.into(), label("trueLabel")), (false.into(), label("falseLabel"))])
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
