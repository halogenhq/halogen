use std::marker::PhantomData;

use schemars::Schema;

use crate::form::json_schema::one_of;
use crate::i18n::Label;
use crate::model_column::{HasQuery, ModelColumn, Ternary};
use crate::schema;
use crate::table::callback::{Argument, QueryClosure};
use crate::table::{Constraint, Filter, FilterSpec, FilterValue, TableFilter, filter};

/// Filters on yes, no or either: a `bool` or `Option<bool>` column on its value, another nullable
/// column on whether it is set, or for a filter of no column, what its
/// [`query_with`](Self::query_with) makes of the choice.
///
/// ```ignore
/// TernaryFilter::new(User::email_verified_at)
///     .name("verified")
///     .placeholder("All users")
///     .true_label("Verified")
///     .false_label("Not verified")
/// ```
pub struct TernaryFilter<M> {
    spec: TernaryFilterSpec,
    model: PhantomData<fn() -> M>,
}

struct TernaryFilterSpec {
    filter: Filter,
    schema: schema::TernaryFilter,
    placeholder: Option<Label>,
    true_label: Option<Label>,
    false_label: Option<Label>,
    checks_null: bool,
}

impl<M> std::fmt::Debug for TernaryFilter<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TernaryFilter")
            .field("name", &self.spec.filter.name())
            .field("checks_null", &self.spec.checks_null)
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
        Self::with_filter(Filter::new(column.name()), <C::Value as Ternary>::should_check_null())
    }

    /// A filter of yes, no or either on no column, which keeps the records that its
    /// [`query_with`](Self::query_with) keeps for the choice: "Has comments" through the post's
    /// comments.
    ///
    /// ```ignore
    /// TernaryFilter::query("has_comments").query_with(|query, _user: &User, value| {
    ///     if value { query.filter(Post::comments.exists()) } else { query.filter(!Post::comments.exists()) }
    /// })
    /// ```
    pub fn query(name: &'static str) -> Self {
        Self::with_filter(Filter::query(name), false)
    }

    fn with_filter(filter: Filter, checks_null: bool) -> Self {
        Self {
            spec: TernaryFilterSpec {
                filter,
                schema: schema::TernaryFilter::default(),
                placeholder: None,
                true_label: None,
                false_label: None,
                checks_null,
            },
            model: PhantomData,
        }
    }

    /// Sets the label of the choice that doesn't filter. The renderer says "All" without one.
    pub fn placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.spec.placeholder = Some(placeholder.into());
        self
    }

    /// Sets the label of the choice that keeps `true`, or set, values. The renderer says "Yes"
    /// without one.
    pub fn true_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.true_label = Some(label.into());
        self
    }

    /// Sets the label of the choice that keeps `false`, or null, values. The renderer says "No"
    /// without one.
    pub fn false_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.false_label = Some(label.into());
        self
    }

    /// Keeps the `true`, or set, values while the query string sets none of the table's filters, as
    /// when the list first opens, or the `false`, or null, ones with `default(false)`.
    pub fn default(mut self, value: bool) -> Self {
        self.spec.schema.default = Some(if value { "1" } else { "0" }.to_owned());
        self
    }
}

impl<M: HasQuery> TernaryFilter<M> {
    /// Keeps the records that `query` keeps of the model's query for the panel's user and the
    /// choice, `true` for yes and `false` for no, on a filter that [`query`](Self::query) names. A
    /// blank filter keeps every record, and runs no closure. On a filter of a column, which keeps
    /// the column's values, the panel fails to boot.
    pub fn query_with<U, F>(mut self, query: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(M::Query, &U, bool) -> M::Query + Send + Sync + 'static,
    {
        self.spec.filter.set_closure(QueryClosure::new(
            move |builder: M::Query, user: &U, argument: &Argument| match argument {
                Argument::Choice(value) => query(builder, user, *value),
                _ => builder,
            },
        ));
        self
    }
}

filter!(TernaryFilter);

impl FilterSpec for TernaryFilterSpec {
    fn to_schema(&self) -> schema::Filter {
        schema::TernaryFilter {
            filter: self.filter.base(),
            placeholder: self.placeholder.as_ref().map(Label::text),
            true_label: self.true_label.as_ref().map(Label::text),
            false_label: self.false_label.as_ref().map(Label::text),
            ..self.schema.clone()
        }
        .into()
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
        if self.filter.closure().is_some() {
            return self.filter.queried(Argument::Choice(value));
        }
        let column = self.filter.column()?;
        Some(match (self.checks_null, value) {
            (true, true) => Constraint::IsNotNull(column),
            (true, false) => Constraint::IsNull(column),
            (false, value) => Constraint::Equals(column, value.into()),
        })
    }

    fn problems(&self, owner: &str) -> Vec<String> {
        match (self.filter.column(), self.filter.closure()) {
            (Some(column), Some(_)) => vec![format!(
                "{owner}'s `{}` filter is a filter of the `{column}` column, which keeps its values: drop its \
                 `query_with`, or name a filter of a query with `TernaryFilter::query`",
                self.filter.name()
            )],
            _ => Vec::new(),
        }
    }

    /// `true` or `false`, titled by the labels that the filter sets.
    fn json_schema(&self) -> Schema {
        let label = |label: &Option<Label>| label.as_ref().map(Label::text).unwrap_or_default();
        one_of([
            (true.into(), label(&self.true_label)),
            (false.into(), label(&self.false_label)),
        ])
    }
}

impl<M: 'static> TableFilter<M> for TernaryFilter<M> {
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
    fn labels_are_props() {
        let filter = TernaryFilter::<Post>::new(Post::PUBLISHED_AT)
            .name("scheduled")
            .placeholder("Any post")
            .true_label("Scheduled")
            .false_label("Draft")
            .default(false);
        assert_eq!(
            serde_json::to_value(filter.spec.to_schema()).unwrap(),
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

    fn choice(filter: &TernaryFilter<Post>, value: &str) -> Vec<String> {
        let Some(Constraint::Query(callback)) = filter.spec.constraint(&value.into()) else {
            panic!("{value:?} runs the filter's closure");
        };
        callback.queried(&"ann".to_owned())
    }

    #[test]
    fn its_closure_gets_the_choice_and_doesnt_run_while_it_is_blank() {
        let filter = TernaryFilter::<Post>::query("has_comments").query_with(|mut query, user: &String, value| {
            query.push(format!("{user}: {value}"));
            query
        });
        assert_eq!(filter.spec.filter().column(), None);
        assert_eq!(choice(&filter, "1"), ["ann: true"]);
        assert_eq!(choice(&filter, "false"), ["ann: false"]);
        for value in ["", "maybe"] {
            assert_eq!(filter.spec.constraint(&value.into()), None, "{value:?}");
        }
        let table = crate::table::Table::<Post>::new().filters((filter,));
        assert!(
            table
                .spec
                .constraints(None, Vec::<(&str, FilterValue)>::new())
                .is_empty()
        );
    }

    #[test]
    fn a_filter_of_a_column_takes_no_closure() {
        let queried = TernaryFilter::<Post>::new(Post::PUBLISHED).query_with(|query, _: &String, _| query);
        assert_eq!(
            queried.spec.problems("Posts"),
            [
                "Posts's `published` filter is a filter of the `published` column, which keeps its values: drop its \
              `query_with`, or name a filter of a query with `TernaryFilter::query`"
            ]
        );
        assert!(
            TernaryFilter::<Post>::new(Post::PUBLISHED)
                .spec
                .problems("Posts")
                .is_empty()
        );
    }

    #[test]
    fn values_other_than_yes_and_no_are_ignored() {
        let filter = TernaryFilter::<Post>::new(Post::PUBLISHED);
        assert_eq!(
            filter.spec.constraint(&"false".into()),
            Some(Constraint::Equals("published", json!(false)))
        );
        for value in ["", "2", "yes", "TRUE"] {
            assert_eq!(filter.spec.constraint(&value.into()), None, "{value:?}");
        }
        assert_eq!(filter.spec.constraint(&["1"].into()), None);
    }
}
