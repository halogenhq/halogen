use std::marker::PhantomData;

use crate::schema;
use crate::table::{Constraint, Filter, FilterValue, TableFilter};

/// A checkbox that applies the resource's own query while it is on, as Filament's `Filter` does.
/// The resource gives the query in a method marked with the filter's name, which
/// `#[halogen::resource]` requires:
///
/// ```ignore
/// fn table(table: Table<Post>) -> Table<Post> {
///     table.filters([QueryFilter::new("mine").label("My posts").toggle()])
/// }
///
/// #[filter("mine")]
/// fn mine(query: Builder<Post>, user: &User, value: &FilterValue) -> Builder<Post> {
///     query.filter(Post::user_id.eq(user.id))
/// }
/// ```
///
/// The method runs while `filter[mine]` is `1` or `true`, with that value.
pub struct QueryFilter<M> {
    filter: Filter,
    model: PhantomData<fn() -> M>,
}

impl<M> QueryFilter<M> {
    /// The filter that reads `filter[name]`, which the resource's `#[filter("name")]` method applies.
    pub fn new(name: &'static str) -> Self {
        Self {
            filter: Filter::query(name),
            model: PhantomData,
        }
    }

    /// Sets the label, as words or a key of the application's [`Catalog`](crate::i18n::Catalog). It
    /// defaults to the filter's name, as in "Mine".
    pub fn label(mut self, label: impl Into<crate::i18n::Label>) -> Self {
        self.filter.set_label(label.into());
        self
    }

    /// Shows a toggle rather than a checkbox.
    pub fn toggle(mut self) -> Self {
        self.filter.prop("toggle", true);
        self
    }

    /// Turns the filter on while the query string sets none of the table's filters, as when the
    /// list first opens.
    pub fn default(mut self) -> Self {
        self.filter.prop("default", "1");
        self
    }
}

impl<M: 'static> TableFilter<M> for QueryFilter<M> {
    fn to_schema(&self) -> schema::Filter {
        self.filter.to_schema("QueryFilter")
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        value
            .is_on()
            .then(|| Constraint::Query(self.filter.name(), value.clone()))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_query_filter_is_a_checkbox_or_a_toggle_on_no_column() {
        let filter = QueryFilter::<Post>::new("mine").label("My posts").toggle().default();
        assert_eq!(
            serde_json::to_value(filter.to_schema()).unwrap(),
            json!({ "component": "QueryFilter", "name": "mine", "label": "My posts", "toggle": true, "default": "1" })
        );
        assert_eq!(filter.filter().column(), None);
        let schema = serde_json::to_value(QueryFilter::<Post>::new("mine").to_schema()).unwrap();
        assert_eq!(schema["label"], json!("Mine"));
        assert!(schema.get("toggle").is_none());
    }

    #[test]
    fn it_applies_while_it_is_on() {
        let filter = QueryFilter::<Post>::new("mine");
        for on in ["1", "true"] {
            assert_eq!(
                filter.constraint(&on.into()),
                Some(Constraint::Query("mine", on.into()))
            );
        }
        for off in [FilterValue::from("0"), "yes".into(), ["1"].into()] {
            assert_eq!(filter.constraint(&off), None, "{off:?}");
        }
    }
}
