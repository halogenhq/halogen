use std::borrow::Cow;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::validation::{InvalidInput, Rule, Rules};
use schemars::Schema;
use serde_json::{Map, Value, json};

use crate::action::form_action::form_actions_problem;
use crate::action::{Input, InputField};
use crate::custom::HostProps;
use crate::form::options::unserved_choice;
use crate::form::state::{after_validation_problem, live_fields_problem};
use crate::form::{FieldAccess, Form, FormSpec, Operation};
use crate::form::{html_entry_problem, save_buttons_problem};
use crate::i18n::Label;
use crate::model_column::HasQuery;
use crate::resource::BoxFuture;
use crate::resource::engine::viewer::Viewer;
use crate::schema::{self, Custom};
use crate::table::callback::{Argument, QueryClosure};
use crate::table::{Constraint, Filter, FilterSpec, FilterValue, TableFilter, filter_modifiers};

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
    pub fn new(label: impl Into<Label>) -> Self {
        Self {
            label: label.into().text(),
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

type Indicators = Arc<dyn Fn(&FilterValue) -> Vec<schema::FilterIndicator> + Send + Sync>;

/// What reads a custom filter's value as its typed input, and the form of a
/// [`QueryFilter`](crate::table::QueryFilter) that collects it.
#[derive(Clone)]
pub struct FilterInput {
    form: Option<Arc<FormSpec>>,
    access: FieldAccess,
    values: fn(&FilterValue) -> Option<Map<String, Value>>,
    accepts: fn(Map<String, Value>) -> bool,
    input_schema: fn() -> Schema,
    indicators: Option<Indicators>,
}

impl std::fmt::Debug for FilterInput {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FilterInput")
            .field("form", &self.form)
            .finish_non_exhaustive()
    }
}

impl FilterInput {
    pub(crate) fn form(&self) -> Option<&FormSpec> {
        self.form.as_deref()
    }

    /// The input of a user who may do `access` with the form's fields: the others' values count for nothing.
    pub(super) fn with_access(&self, access: &FieldAccess) -> Self {
        Self {
            access: access.clone(),
            ..self.clone()
        }
    }

    /// `value` without the fields that the user may not fill in, or `None` when it holds no other.
    pub(super) fn read<'a>(&self, value: &'a FilterValue) -> Option<Cow<'a, FilterValue>> {
        match value {
            FilterValue::Fields(fields) if self.sets_locked(value) => {
                let mut fields = fields.clone();
                fields.retain(|field, _| !self.access.is_locked(field));
                (!fields.is_empty()).then_some(Cow::Owned(FilterValue::Fields(fields)))
            }
            value => Some(Cow::Borrowed(value)),
        }
    }

    /// Whether `value` sets a field that the user may not fill in.
    pub(crate) fn sets_locked(&self, value: &FilterValue) -> bool {
        value
            .fields()
            .is_some_and(|fields| fields.keys().any(|field| self.access.is_locked(field)))
    }

    fn values_of(&self, value: &FilterValue) -> Option<Map<String, Value>> {
        (self.values)(&*self.read(value)?)
    }

    pub(super) fn of<I: Input>() -> Self {
        Self {
            form: None,
            access: FieldAccess::default(),
            values: values::<I>,
            accepts: |values| I::decode(values).is_ok(),
            input_schema: I::json_schema,
            indicators: None,
        }
    }

    pub(super) fn of_form<I: Input>(form: Form<I>) -> Self {
        Self {
            form: Some(Arc::new(form.into())),
            ..Self::of::<I>()
        }
    }

    pub(super) fn set_indicators<I: Input>(
        &mut self,
        indicators: impl Fn(&I) -> Vec<Indicator> + Send + Sync + 'static,
    ) {
        self.indicators = Some(Arc::new(move |value| match input::<I>(value) {
            Some(input) => indicators(&input).iter().map(Indicator::to_schema).collect(),
            None => Vec::new(),
        }));
    }

    /// What keeps the form from collecting the value of `owner`, the filter.
    pub(crate) fn form_problems(&self, owner: &str) -> Vec<String> {
        let Some(form) = &self.form else {
            return Vec::new();
        };
        let mut problems: Vec<String> = form
            .check(&[])
            .err()
            .into_iter()
            .map(|error| format!("{owner}: {error}"))
            .collect();
        for field in form.fields() {
            let need = if field.is_file_upload() {
                "a filter stores no file"
            } else if let Some(need) = unserved_choice(field) {
                need
            } else {
                continue;
            };
            problems.push(format!("{owner} can't have `{}`: {need}", field.name()));
        }
        problems.extend(live_fields_problem(form, owner));
        problems.extend(after_validation_problem(form, owner));
        problems.extend(form_actions_problem(form, owner));
        problems.extend(save_buttons_problem(form, owner));
        problems.extend(html_entry_problem(form, owner));
        problems
    }

    pub(super) fn form_schema(&self) -> Option<schema::Form> {
        self.form.as_ref().map(|form| form.to_schema_for(&self.access))
    }

    /// Whether `value`, the filter's value in the query string, is valid for the filter's input, and holds only
    /// related records that its form offers `viewer`.
    pub(crate) fn is_valid<'a>(&'a self, value: &'a FilterValue, viewer: &'a dyn Viewer) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let Some(values) = self.values_of(value) else {
                return Ok(false);
            };
            let Some(form) = &self.form else {
                return Ok((self.accepts)(values));
            };
            let access = &self.access;
            let wording = crate::form::Wording::current().await;
            let (states, mut values) = match form.resolve(Operation::Create, values, None, access, &[], &wording) {
                Ok(resolved) => resolved,
                Err(_) => return Ok(false),
            };
            let unique = |_| -> Rule { unreachable!("a filter's form has no unique field") };
            match form
                .validate_resolved(Operation::Create, &states, &mut values, access, Rules::new(), unique)
                .await
            {
                Ok(()) => Ok(viewer.may_choose(form, &values).await? && (self.accepts)(values)),
                Err(error) if error.downcast_ref::<InvalidInput>().is_some() => Ok(false),
                Err(error) => Err(error),
            }
        })
    }

    /// What the form's fields hold for `value`, a valid value, by the types of the filter's input.
    pub(crate) fn form_values(&self, value: &FilterValue) -> Map<String, Value> {
        let mut values = self.values_of(value).unwrap_or_default();
        values.retain(|_, value| !value.is_null());
        values
    }

    /// Whether `value` decodes as the filter's input.
    pub(super) fn decodes(&self, value: &FilterValue) -> bool {
        self.values_of(value).is_some_and(self.accepts)
    }

    // Whether the input has every field that `value` sets.
    pub(crate) fn names_all(&self, value: &FilterValue) -> bool {
        let schema = self.json_schema().to_value();
        let named = |name: &String| match &self.form {
            Some(form) => form.fields().any(|field| field.name() == name),
            None => schema["additionalProperties"] != json!(false) || !schema["properties"][name].is_null(),
        };
        value.fields().is_none_or(|fields| fields.keys().all(named))
    }

    /// The chips that say what `value`, a valid value, keeps.
    pub(crate) fn indicators(&self, value: &FilterValue) -> Vec<schema::FilterIndicator> {
        match (&self.indicators, self.read(value)) {
            (Some(indicators), Some(value)) => indicators(&value),
            _ => Vec::new(),
        }
    }

    /// The JSON Schema 2020-12 of the input: the form's fields, as its create form takes them, or else
    /// the input's own (see [`Input::json_schema`]).
    pub(super) fn json_schema(&self) -> Schema {
        match &self.form {
            Some(form) => form.json_schema(Operation::Create, &self.access),
            None => (self.input_schema)(),
        }
    }
}

fn values<I: Input>(value: &FilterValue) -> Option<Map<String, Value>> {
    match value.to_json() {
        Value::Object(values) => Some(I::from_query(values)),
        _ => None,
    }
}

pub(super) fn input<I: Input>(value: &FilterValue) -> Option<I> {
    I::decode(values::<I>(value)?).ok()
}

/// The filter that [`CustomFilter::new`](crate::custom::CustomFilter::new) makes, of a `Table<M>`,
/// whose component writes the input `I`, which its [`query_with`](Self::query_with) receives.
pub struct HostFilter<M, I> {
    spec: HostFilterSpec,
    model: PhantomData<fn() -> (M, I)>,
}

struct HostFilterSpec {
    filter: Filter,
    component: &'static str,
    props: HostProps,
    input: FilterInput,
}

impl<M, I> std::fmt::Debug for HostFilter<M, I> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostFilter")
            .field("name", &self.spec.filter.name())
            .field("component", &self.spec.component)
            .finish_non_exhaustive()
    }
}

impl<M, I: Input> HostFilter<M, I> {
    pub(crate) fn new(name: &'static str, component: &'static str, props: HostProps) -> Self {
        Self {
            spec: HostFilterSpec {
                filter: Filter::query(name),
                component,
                props,
                input: FilterInput::of::<I>(),
            },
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
        self.spec.input.set_indicators(indicators);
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
        self.spec.filter.set_closure(QueryClosure::new(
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

impl FilterSpec for HostFilterSpec {
    fn to_schema(&self) -> schema::Filter {
        schema::CustomFilter {
            component: self.component.into(),
            name: self.filter.name().into(),
            label: self.filter.label(),
            always_on: self.filter.is_always_visible(),
            promoted: self.filter.is_promoted(),
            custom: Custom::Filter,
            props: self.props.value(),
        }
        .into()
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        if value.fields().is_some() && self.input.decodes(value) {
            self.filter.queried(Argument::Value(value.clone()))
        } else {
            None
        }
    }

    fn input(&self) -> Option<&FilterInput> {
        Some(&self.input)
    }

    fn json_schema(&self) -> Schema {
        self.input.json_schema()
    }
}

impl<M: 'static, I: Input + Sync> TableFilter<M> for HostFilter<M, I> {
    fn into_spec(self: Box<Self>) -> Box<dyn FilterSpec> {
        Box::new(self.spec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_column::fixtures::Post;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize)]
    struct Near {
        venue: i64,
        km: u32,
    }

    impl Input for Near {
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
        let filter = HostFilter::<Post, Near>::new("near", "VenueRadius", HostProps::new(json!({ "zoom": 11 })))
            .label("Near a venue")
            .always_visible();
        assert_eq!(
            serde_json::to_value(filter.spec.to_schema()).unwrap(),
            json!({
                "component": "VenueRadius",
                "name": "near",
                "label": "Near a venue",
                "alwaysOn": true,
                "custom": "filter",
                "props": { "zoom": 11 },
            })
        );
        assert!(filter.spec.filter().is_query(), "its `query_with` keeps the records");
    }

    #[test]
    fn a_host_filter_applies_the_input_that_its_component_wrote() {
        let filter = HostFilter::<Post, Near>::new("near", "VenueRadius", HostProps::new(()))
            .query_with(|mut query, user: &String, near: &Near| {
                query.push(format!("{user}: venue {} within {} km", near.venue, near.km));
                query
            })
            .indicators_with(|near: &Near| vec![Indicator::new(format!("Within {} km", near.km)).removable()]);
        let value = near("3", "5");
        let Some(Constraint::Query(callback)) = filter.spec.constraint(&value) else {
            panic!("the filter runs its closure");
        };
        assert_eq!(callback.queried(&"ann".to_owned()), ["ann: venue 3 within 5 km"]);
        assert_eq!(
            filter.spec.input.indicators(&value),
            [schema::FilterIndicator {
                label: "Within 5 km".into(),
                removable: true,
                field: None,
            }]
        );
        for unread in [near("3", "far"), FilterValue::from("1")] {
            assert_eq!(filter.spec.constraint(&unread), None, "{unread:?}");
            assert!(filter.spec.input.indicators(&unread).is_empty());
        }
    }
}
