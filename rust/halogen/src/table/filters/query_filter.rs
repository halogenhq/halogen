use std::any::Any;
use std::marker::PhantomData;

use schemars::Schema;

use super::custom::{FilterForm, Indicator, InputForm};
use crate::action::Input;
use crate::form::{Form, json_schema};
use crate::schema;
use crate::table::{Constraint, Filter, FilterValue, TableFilter, filter_modifiers};

/// A filter that applies the resource's own query, as Filament's `Filter` does: a checkbox while it
/// is on, or with [`schema`](Self::schema), the values of a form of its own. The resource gives the
/// query in a method marked with the filter's name, which `#[halogen::resource]` requires:
///
/// ```ignore
/// fn table(table: Table<Post>) -> Table<Post> {
///     table.filters((
///         QueryFilter::new("mine").label("My posts").toggle(),
///         QueryFilter::new("reading_time").schema(|form: Form<ReadingTime>| {
///             form.columns(2).components((
///                 TextInput::new(ReadingTime::min).integer().min_value(0),
///                 TextInput::new(ReadingTime::max).integer().min_value(0),
///             ))
///         }),
///     ))
/// }
///
/// #[filter("mine")]
/// fn mine(query: Builder<Post>, user: &User, value: &FilterValue) -> Builder<Post> {
///     query.filter(Post::user_id.eq(user.id))
/// }
///
/// #[filter("reading_time")]
/// fn reading_time(query: Builder<Post>, _user: &User, input: &ReadingTime) -> Builder<Post> {
///     query.filter(Post::reading_minutes.ge(input.min.unwrap_or(0)))
/// }
/// ```
///
/// A checkbox's method runs while `filter[mine]` is `1` or `true`, with that value. A form's runs
/// while the query string sets its fields, as `filter[reading_time][min]=5`, with the input that its
/// fields' rules validated. Invalid values leave the list unfiltered by it.
pub struct QueryFilter<M> {
    filter: Filter,
    form: Option<Box<dyn TypedForm>>,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for QueryFilter<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("QueryFilter").finish_non_exhaustive()
    }
}

impl<M> QueryFilter<M> {
    /// The filter that reads `filter[name]`, which the resource's `#[filter("name")]` method applies.
    pub fn new(name: &'static str) -> Self {
        Self {
            filter: Filter::query(name),
            form: None,
            model: PhantomData,
        }
    }

    filter_modifiers!();

    /// Shows a toggle rather than a checkbox.
    pub fn toggle(mut self) -> Self {
        self.filter.prop("toggle", true);
        self
    }

    /// Turns the filter on while the query string sets none of the table's filters, as when the
    /// list first opens.
    ///
    /// # Panics
    ///
    /// On a filter with a form, which has no "on".
    #[track_caller]
    pub fn default(mut self) -> Self {
        assert!(
            self.form.is_none(),
            "QueryFilter `{}` has a form, which can't be on by default",
            self.filter.name()
        );
        self.filter.prop("default", "1");
        self
    }

    /// Collects the filter's value with the form that `form` builds over the input `I`, which
    /// derives [`Input`] as an action's modal does. The resource's `#[filter(name)]` method then
    /// receives `&I`, validated by the form's fields.
    ///
    /// # Panics
    ///
    /// When the filter is on by [`default`](Self::default) or a [`toggle`](Self::toggle).
    #[track_caller]
    pub fn schema<I: Input + Sync>(mut self, form: impl FnOnce(Form<I>) -> Form<I>) -> Self {
        assert!(
            !self.filter.has_prop("default") && !self.filter.has_prop("toggle"),
            "QueryFilter `{}` with a form is neither a toggle nor on by default",
            self.filter.name()
        );
        let form = InputForm::new(form(Form::new()));
        self.filter.prop(
            "form",
            serde_json::to_value(form.to_schema()).expect("a form's schema serializes"),
        );
        self.form = Some(Box::new(form));
        self
    }

    /// Gives the chips that say above the list what the filter keeps, for the input of its form,
    /// which [`schema`](Self::schema) builds. Without them, the filter's chip says its label.
    ///
    /// ```ignore
    /// QueryFilter::new("reading_time")
    ///     .schema(|form: Form<ReadingTime>| form.components((..)))
    ///     .indicators_with(|input: &ReadingTime| match input.min {
    ///         Some(min) => vec![Indicator::new(format!("At least {min} min")).removing(ReadingTime::min)],
    ///         None => Vec::new(),
    ///     })
    /// ```
    ///
    /// # Panics
    ///
    /// Before [`schema`](Self::schema), or on another input than the form's.
    #[track_caller]
    pub fn indicators_with<I: Input + Sync>(
        mut self,
        indicators: impl Fn(&I) -> Vec<Indicator> + Send + Sync + 'static,
    ) -> Self {
        let name = self.filter.name();
        let form = self
            .form
            .as_mut()
            .and_then(|form| form.as_any_mut().downcast_mut::<InputForm<I>>())
            .unwrap_or_else(|| {
                panic!("QueryFilter `{name}`'s indicators read the input of the form that `schema` builds first")
            });
        form.set_indicators(indicators);
        self
    }
}

/// A custom filter's form, which its input's type finds again.
trait TypedForm: FilterForm {
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<I: Input + Sync> TypedForm for InputForm<I> {
    fn as_any_mut(&mut self) -> &mut dyn Any {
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
        let applies = match &self.form {
            Some(form) => value.fields().is_some() && form.decodes(value),
            None => value.is_on(),
        };
        applies.then(|| Constraint::Query(self.filter.name(), value.clone()))
    }

    fn form(&self) -> Option<&dyn FilterForm> {
        self.form.as_deref().map(|form| form as &dyn FilterForm)
    }

    /// Its form's fields, or `true` for the checkbox that turns it on.
    fn json_schema(&self) -> Schema {
        match &self.form {
            Some(form) => form.json_schema(),
            None => json_schema::schema(serde_json::json!({ "const": true })),
        }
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
