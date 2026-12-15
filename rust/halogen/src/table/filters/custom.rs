//! Custom filters, whose value is a typed [`Input`] that the filter's `query_with` receives: a
//! [`QueryFilter`](super::query_filter::QueryFilter) whose form collects it, validated by the form's
//! fields, or a [`HostFilter`] whose control is a component of the host's asset module
//! ([`CustomFilter`](crate::custom::CustomFilter)), and the chips that say what each keeps.

use std::marker::PhantomData;

use laravel::validation::{InvalidInput, Rule, Rules};
use schemars::Schema;
use serde_json::{Map, Value};

use crate::action::{Input, InputField};
use crate::form::{FieldAccess, Form, Operation};
use crate::model_column::HasQuery;
use crate::resource::BoxFuture;
use crate::schema::{self, Custom};
use crate::table::callback::{Argument, QueryClosure};
use crate::table::{Constraint, Filter, FilterValue, TableFilter, filter_modifiers};

/// A chip above the list that says what a custom filter keeps, which the filter's
/// `indicators_with` gives for its input, as
/// [`QueryFilter::indicators_with`](crate::table::QueryFilter::indicators_with) does.
///
/// ```ignore
/// Indicator::new(format!("Reading time from {min} min")).removing(ReadingTime::min)
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Indicator {
    label: String,
    removable: bool,
    field: Option<&'static str>,
}

impl Indicator {
    /// A chip that says `label`, which the user can't remove on its own.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            removable: false,
            field: None,
        }
    }

    /// Lets the user remove the chip, which clears the whole filter.
    pub fn removable(mut self) -> Self {
        self.removable = true;
        self
    }

    /// Lets the user remove the chip, which clears `field` of the filter's input and keeps its other
    /// fields.
    pub fn removing<I, T>(mut self, field: InputField<I, T>) -> Self
    where
        InputField<I, T>: crate::ModelColumn<I>,
    {
        self.removable = true;
        self.field = Some(crate::ModelColumn::name(&field));
        self
    }

    fn to_schema(&self) -> schema::FilterIndicator {
        schema::FilterIndicator {
            label: self.label.clone(),
            removable: self.removable,
            field: self.field.map(Into::into),
        }
    }
}

/// What reads a custom filter's value: a [`QueryFilter`](crate::table::QueryFilter)'s form, or a
/// [`HostFilter`]'s typed input.
pub trait FilterForm: Send + Sync {
    /// Whether `value`, the filter's value in the query string, is valid for the filter's input.
    fn is_valid<'a>(&'a self, value: &'a FilterValue) -> BoxFuture<'a, bool>;

    /// Whether `value` decodes as the filter's input.
    fn decodes(&self, value: &FilterValue) -> bool;

    /// The chips that say what `value`, a valid value, keeps.
    fn indicators(&self, value: &FilterValue) -> Vec<schema::FilterIndicator>;

    /// The JSON Schema 2020-12 of the filter's input: an object of its fields.
    fn json_schema(&self) -> Schema;
}

type BoxIndicators<I> = Box<dyn Fn(&I) -> Vec<Indicator> + Send + Sync>;

/// The chips that a custom filter's `indicators_with` gives for its input `I`, if it gives any.
struct Indicators<I>(Option<BoxIndicators<I>>);

impl<I: Input> Indicators<I> {
    fn of(&self, value: &FilterValue) -> Vec<schema::FilterIndicator> {
        match (&self.0, input::<I>(value)) {
            (Some(indicators), Some(input)) => indicators(&input).iter().map(Indicator::to_schema).collect(),
            _ => Vec::new(),
        }
    }
}

/// The form of a [`QueryFilter`](crate::table::QueryFilter) over the input `I`.
pub(crate) struct InputForm<I> {
    form: Form<I>,
    indicators: Indicators<I>,
}

impl<I: Input> InputForm<I> {
    pub(crate) fn new(form: Form<I>) -> Self {
        Self {
            form,
            indicators: Indicators(None),
        }
    }

    pub(crate) fn set_indicators(&mut self, indicators: impl Fn(&I) -> Vec<Indicator> + Send + Sync + 'static) {
        self.indicators = Indicators(Some(Box::new(indicators)));
    }

    /// The form's schema, which the filter's control draws.
    pub(crate) fn to_schema(&self) -> schema::Form {
        self.form.to_schema()
    }
}

/// The values of a filter's fields as its input reads them, typed as each field's type takes them
/// from a query string.
fn values<I: Input>(value: &FilterValue) -> Option<Map<String, Value>> {
    match value.to_json() {
        Value::Object(values) => Some(I::from_query(values)),
        _ => None,
    }
}

/// The input that `value`, a custom filter's value in the query string, decodes to.
pub(crate) fn input<I: Input>(value: &FilterValue) -> Option<I> {
    I::decode(values::<I>(value)?).ok()
}

impl<I: Input + Sync> FilterForm for InputForm<I> {
    fn is_valid<'a>(&'a self, value: &'a FilterValue) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let Some(values) = values::<I>(value) else {
                return Ok(false);
            };
            let access = FieldAccess::default();
            let (states, mut values) = match self.form.resolve(Operation::Create, values, None, &access, &[]) {
                Ok(resolved) => resolved,
                Err(_) => return Ok(false),
            };
            let unique = |_| -> Rule { unreachable!("a filter's form has no unique field") };
            match self
                .form
                .validate_resolved(Operation::Create, &states, &mut values, &access, Rules::new(), unique)
                .await
            {
                Ok(()) => Ok(I::decode(values).is_ok()),
                Err(error) if error.downcast_ref::<InvalidInput>().is_some() => Ok(false),
                Err(error) => Err(error),
            }
        })
    }

    fn decodes(&self, value: &FilterValue) -> bool {
        input::<I>(value).is_some()
    }

    fn indicators(&self, value: &FilterValue) -> Vec<schema::FilterIndicator> {
        self.indicators.of(value)
    }

    /// The form's fields, as its create form takes them.
    fn json_schema(&self) -> Schema {
        self.form.json_schema(Operation::Create, &FieldAccess::default())
    }
}

/// The filter that [`CustomFilter::new`](crate::custom::CustomFilter::new) makes, of a `Table<M>`,
/// whose component writes the input `I`, which its [`query_with`](Self::query_with) receives.
pub struct HostFilter<M, I> {
    filter: Filter,
    component: &'static str,
    props: Value,
    indicators: Indicators<I>,
    model: PhantomData<fn() -> M>,
}

impl<M, I> std::fmt::Debug for HostFilter<M, I> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostFilter")
            .field("name", &self.filter.name())
            .field("component", &self.component)
            .finish_non_exhaustive()
    }
}

impl<M, I: Input> HostFilter<M, I> {
    pub(crate) fn new(name: &'static str, component: &'static str, props: Value) -> Self {
        Self {
            filter: Filter::query(name),
            component,
            props,
            indicators: Indicators(None),
            model: PhantomData,
        }
    }

    filter_modifiers!();

    /// Gives the chips that say above the list what the filter keeps, for the input that its
    /// component wrote. Without them, the filter's chip says its label.
    ///
    /// ```ignore
    /// VenueRadius::new("near", VenueRadiusProps { zoom: 11 })
    ///     .indicators_with(|near: &Near| vec![Indicator::new(format!("Within {} km", near.km)).removable()])
    /// ```
    pub fn indicators_with(mut self, indicators: impl Fn(&I) -> Vec<Indicator> + Send + Sync + 'static) -> Self {
        self.indicators = Indicators(Some(Box::new(indicators)));
        self
    }
}

impl<M: HasQuery, I: Input> HostFilter<M, I> {
    /// Keeps the records that `query` keeps of the model's query for the panel's user and the input
    /// that the filter's component wrote, as in
    /// `query_with(|query, _user: &User, near: &Near| query.filter(Meetup::venue_id.eq(near.venue)))`.
    /// Without it, the filter keeps every record, which the panel refuses at boot.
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

impl<M: 'static, I: Input + Sync> TableFilter<M> for HostFilter<M, I> {
    fn to_schema(&self) -> schema::Filter {
        schema::CustomFilter {
            component: self.component.into(),
            name: self.filter.name().into(),
            label: self.filter.label(),
            always_on: self.filter.is_always_visible(),
            custom: Custom::Filter,
            props: self.props.clone(),
        }
        .into()
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        match value.fields().is_some() && self.decodes(value) {
            true => self.filter.queried(Argument::Value(value.clone())),
            false => None,
        }
    }

    fn form(&self) -> Option<&dyn FilterForm> {
        Some(self)
    }

    fn json_schema(&self) -> Schema {
        FilterForm::json_schema(self)
    }
}

impl<M: 'static, I: Input + Sync> FilterForm for HostFilter<M, I> {
    fn is_valid<'a>(&'a self, value: &'a FilterValue) -> BoxFuture<'a, bool> {
        let decodes = self.decodes(value);
        Box::pin(async move { Ok(decodes) })
    }

    fn decodes(&self, value: &FilterValue) -> bool {
        input::<I>(value).is_some()
    }

    fn indicators(&self, value: &FilterValue) -> Vec<schema::FilterIndicator> {
        self.indicators.of(value)
    }

    /// The input's own (see [`Input::json_schema`]).
    fn json_schema(&self) -> Schema {
        I::json_schema()
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[derive(Serialize, Deserialize)]
    struct Near {
        venue: i64,
        km: u32,
    }

    impl Input for Near {
        fn decode(values: Map<String, Value>) -> laravel::Result<Self> {
            Ok(serde_json::from_value(Value::Object(values))?)
        }

        fn from_query(mut values: Map<String, Value>) -> Map<String, Value> {
            for value in values.values_mut() {
                if let Some(number) = value.as_str().and_then(|text| text.parse::<i64>().ok()) {
                    *value = number.into();
                }
            }
            values
        }
    }

    fn near(venue: &str, km: &str) -> FilterValue {
        FilterValue::Fields([("venue".into(), venue.into()), ("km".into(), km.into())].into())
    }

    #[test]
    fn a_host_filter_is_its_component_with_its_props_and_its_kind() {
        let filter = HostFilter::<Post, Near>::new("near", "VenueRadius", json!({ "zoom": 11 }))
            .label("Near a venue")
            .always_visible();
        assert_eq!(
            serde_json::to_value(filter.to_schema()).unwrap(),
            json!({
                "component": "VenueRadius",
                "name": "near",
                "label": "Near a venue",
                "alwaysOn": true,
                "custom": "filter",
                "props": { "zoom": 11 },
            })
        );
        assert!(filter.filter().is_query(), "its `query_with` keeps the records");
    }

    #[test]
    fn a_host_filter_applies_the_input_that_its_component_wrote() {
        let filter = HostFilter::<Post, Near>::new("near", "VenueRadius", Value::Null)
            .query_with(|mut query, user: &String, near: &Near| {
                query.push(format!("{user}: venue {} within {} km", near.venue, near.km));
                query
            })
            .indicators_with(|near: &Near| vec![Indicator::new(format!("Within {} km", near.km)).removable()]);
        let value = near("3", "5");
        let Some(Constraint::Query(callback)) = filter.constraint(&value) else {
            panic!("the filter runs its closure");
        };
        assert_eq!(
            callback.apply(Vec::<String>::new(), &"ann".to_owned()).unwrap(),
            ["ann: venue 3 within 5 km"]
        );
        assert_eq!(
            filter.indicators(&value),
            [schema::FilterIndicator {
                label: "Within 5 km".into(),
                removable: true,
                field: None,
            }]
        );
        for unread in [near("3", "far"), FilterValue::from("1")] {
            assert_eq!(filter.constraint(&unread), None, "{unread:?}");
            assert!(filter.indicators(&unread).is_empty());
        }
    }
}
