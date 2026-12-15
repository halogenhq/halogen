use std::marker::PhantomData;

use schemars::Schema;

use super::custom::{FilterForm, Indicator, InputForm, input};
use crate::action::Input;
use crate::form::{Form, json_schema};
use crate::model_column::HasQuery;
use crate::schema;
use crate::table::callback::{Argument, QueryClosure};
use crate::table::{Constraint, Filter, FilterValue, TableFilter, filter_modifiers};

/// A filter that applies its own query, as Filament's `Filter` does: a checkbox while it is on, or
/// with [`schema`](Self::schema), the values of a form of its own over the input `I`. Its
/// [`query_with`](Self::query_with) gives the query, typed by the panel's user and the form's input:
///
/// ```ignore
/// fn table(table: Table<Post>) -> Table<Post> {
///     table.filters((
///         QueryFilter::new("mine")
///             .label("My posts")
///             .toggle()
///             .query_with(|query, user: &User| query.filter(Post::user_id.eq(user.id))),
///         QueryFilter::new("reading_time")
///             .schema(|form: Form<ReadingTime>| {
///                 form.columns(2).components((
///                     TextInput::new(ReadingTime::min).integer().min_value(0),
///                     TextInput::new(ReadingTime::max).integer().min_value(0),
///                 ))
///             })
///             .query_with(|query, _user: &User, input: &ReadingTime| {
///                 query.filter(Post::reading_minutes.ge(input.min.unwrap_or(0)))
///             }),
///     ))
/// }
/// ```
///
/// A checkbox's query runs while `filter[mine]` is `1` or `true`. A form's runs while the query
/// string sets its fields, as `filter[reading_time][min]=5`, with the input that its fields' rules
/// validated. Invalid values leave the list unfiltered by it. A guest's list runs none: it reaches
/// no record while the filter is on. A filter without `query_with` keeps every record, which the
/// panel refuses at boot.
pub struct QueryFilter<M, I = bool> {
    filter: Filter,
    toggle: bool,
    default: bool,
    form: Option<InputForm<I>>,
    model: PhantomData<fn() -> M>,
}

impl<M, I> std::fmt::Debug for QueryFilter<M, I> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("QueryFilter")
            .field("name", &self.filter.name())
            .finish_non_exhaustive()
    }
}

impl<M> QueryFilter<M> {
    /// The checkbox that reads `filter[name]`, which keeps the records that its
    /// [`query_with`](Self::query_with) keeps while it is on.
    pub fn new(name: &'static str) -> Self {
        Self {
            filter: Filter::query(name),
            toggle: false,
            default: false,
            form: None,
            model: PhantomData,
        }
    }

    /// Shows a toggle rather than a checkbox.
    pub fn toggle(mut self) -> Self {
        self.toggle = true;
        self
    }

    /// Turns the filter on while the query string sets none of the table's filters, as when the
    /// list first opens.
    pub fn default(mut self) -> Self {
        self.default = true;
        self
    }

    /// Collects the filter's value with the form that `form` builds over the input `I`, which
    /// derives [`Input`] as an action's modal does, in place of the checkbox. The filter's
    /// [`query_with`](QueryFilter::query_with) then receives `&I`, validated by the form's fields,
    /// so give it after the form.
    pub fn schema<I: Input + Sync>(self, form: impl FnOnce(Form<I>) -> Form<I>) -> QueryFilter<M, I> {
        QueryFilter {
            filter: self.filter.without_closure(),
            toggle: false,
            default: false,
            form: Some(InputForm::new(form(Form::new()))),
            model: PhantomData,
        }
    }
}

impl<M: HasQuery> QueryFilter<M> {
    /// Keeps the records that `query` keeps of the model's query for the panel's user while the
    /// filter is on, as in `query_with(|query, user: &User| query.filter(Post::user_id.eq(user.id)))`.
    pub fn query_with<U, F>(mut self, query: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(M::Query, &U) -> M::Query + Send + Sync + 'static,
    {
        self.filter
            .set_closure(QueryClosure::new(move |builder: M::Query, user: &U, _: &Argument| {
                query(builder, user)
            }));
        self
    }
}

impl<M, I> QueryFilter<M, I> {
    filter_modifiers!();
}

impl<M, I: Input + Sync> QueryFilter<M, I> {
    /// Gives the chips that say above the list what the filter keeps, for the input of its form,
    /// which [`schema`](QueryFilter::schema) builds. Without them, the filter's chip says its label.
    ///
    /// ```ignore
    /// QueryFilter::new("reading_time")
    ///     .schema(|form: Form<ReadingTime>| form.components((..)))
    ///     .indicators_with(|input: &ReadingTime| match input.min {
    ///         Some(min) => vec![Indicator::new(format!("At least {min} min")).removing(ReadingTime::min)],
    ///         None => Vec::new(),
    ///     })
    /// ```
    pub fn indicators_with(mut self, indicators: impl Fn(&I) -> Vec<Indicator> + Send + Sync + 'static) -> Self {
        if let Some(form) = &mut self.form {
            form.set_indicators(indicators);
        }
        self
    }
}

impl<M: HasQuery, I: Input + Sync> QueryFilter<M, I> {
    /// Keeps the records that `query` keeps of the model's query for the panel's user and the
    /// input that the filter's form collected, as in
    /// `query_with(|query, _user: &User, input: &ReadingTime| query.filter(..))`.
    pub fn query_with<U, F>(mut self, query: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(M::Query, &U, &I) -> M::Query + Send + Sync + 'static,
    {
        self.filter.set_closure(QueryClosure::new(
            move |builder: M::Query, user: &U, argument: &Argument| match argument {
                Argument::Value(value) => match input::<I>(value) {
                    Some(input) => query(builder, user, &input),
                    None => builder,
                },
                _ => builder,
            },
        ));
        self
    }
}

impl<M: 'static> TableFilter<M> for QueryFilter<M> {
    fn to_schema(&self) -> schema::Filter {
        schema::QueryFilter {
            filter: self.filter.base(),
            toggle: self.toggle,
            default: self.default.then(|| "1".to_owned()),
            form: None,
        }
        .into()
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        match value.is_on() {
            true => self.filter.queried(Argument::Value(value.clone())),
            false => None,
        }
    }

    /// `true`, for the checkbox that turns it on.
    fn json_schema(&self) -> Schema {
        json_schema::schema(serde_json::json!({ "const": true }))
    }
}

impl<M: 'static, I: Input + Sync> TableFilter<M> for QueryFilter<M, I> {
    fn to_schema(&self) -> schema::Filter {
        schema::QueryFilter {
            filter: self.filter.base(),
            toggle: false,
            default: None,
            form: self.form.as_ref().map(InputForm::to_schema),
        }
        .into()
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        let form = self.form.as_ref()?;
        match value.fields().is_some() && form.decodes(value) {
            true => self.filter.queried(Argument::Value(value.clone())),
            false => None,
        }
    }

    fn form(&self) -> Option<&dyn FilterForm> {
        self.form.as_ref().map(|form| form as &dyn FilterForm)
    }

    /// Its form's fields.
    fn json_schema(&self) -> Schema {
        match &self.form {
            Some(form) => form.json_schema(),
            None => json_schema::schema(serde_json::json!({ "type": "object" })),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};
    use serde_json::{Map, Value, json};

    use super::*;
    use crate::model_column::fixtures::Post;

    fn queried(constraint: Option<Constraint>) -> Vec<String> {
        let Some(Constraint::Query(callback)) = constraint else {
            panic!("the filter runs its closure");
        };
        callback.apply(Vec::<String>::new(), &"ann".to_owned()).unwrap()
    }

    #[test]
    fn a_query_filter_is_a_checkbox_or_a_toggle_on_no_column() {
        let filter = QueryFilter::<Post>::new("mine").label("My posts").toggle().default();
        assert_eq!(
            serde_json::to_value(filter.to_schema()).unwrap(),
            json!({ "component": "QueryFilter", "name": "mine", "label": "My posts", "toggle": true, "default": "1" })
        );
        assert_eq!(filter.filter().column(), None);
        assert!(filter.filter().is_query());
        let schema = serde_json::to_value(QueryFilter::<Post>::new("mine").to_schema()).unwrap();
        assert_eq!(schema["label"], json!("Mine"));
        assert!(schema.get("toggle").is_none());
    }

    #[test]
    fn its_closure_runs_only_while_it_is_on() {
        let filter = QueryFilter::<Post>::new("mine").query_with(|mut query, user: &String| {
            query.push(format!("posts of {user}"));
            query
        });
        for on in ["1", "true"] {
            assert_eq!(queried(filter.constraint(&on.into())), ["posts of ann"]);
        }
        for off in [FilterValue::from("0"), "yes".into(), ["1"].into()] {
            assert_eq!(filter.constraint(&off), None, "{off:?}");
        }
    }

    #[test]
    fn without_a_closure_it_asks_nothing_of_the_list() {
        assert_eq!(QueryFilter::<Post>::new("mine").constraint(&"1".into()), None);
    }

    #[derive(Serialize, Deserialize)]
    struct Reading {
        min: u32,
    }

    impl Input for Reading {
        fn decode(values: Map<String, Value>) -> laravel::Result<Self> {
            Ok(serde_json::from_value(Value::Object(values))?)
        }

        fn from_query(mut values: Map<String, Value>) -> Map<String, Value> {
            for value in values.values_mut() {
                if let Some(number) = value.as_str().and_then(|text| text.parse::<u32>().ok()) {
                    *value = number.into();
                }
            }
            values
        }
    }

    #[test]
    fn a_forms_closure_gets_the_typed_input_and_invalid_input_applies_nothing() {
        let filter = QueryFilter::<Post>::new("reading_time")
            .label("Reading time")
            .schema(|form: Form<Reading>| form)
            .query_with(|mut query, _: &String, input: &Reading| {
                query.push(format!("at least {} min", input.min));
                query
            })
            .indicators_with(|input: &Reading| vec![Indicator::new(format!("From {} min", input.min))]);
        let value = FilterValue::from([("min", "5".into())]);
        assert_eq!(queried(filter.constraint(&value)), ["at least 5 min"]);
        assert_eq!(filter.form().unwrap().indicators(&value)[0].label, "From 5 min");
        for invalid in [FilterValue::from([("min", "five".into())]), "1".into()] {
            assert_eq!(filter.constraint(&invalid), None, "{invalid:?}");
        }
        let schema = serde_json::to_value(filter.to_schema()).unwrap();
        assert_eq!(
            (&schema["label"], schema["form"].is_object()),
            (&json!("Reading time"), true)
        );
    }
}
