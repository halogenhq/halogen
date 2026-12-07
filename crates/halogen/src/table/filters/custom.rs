//! Custom filters: a [`QueryFilter`](super::query_filter::QueryFilter) whose form collects a typed
//! [`Input`], which the resource's `#[filter(name)]` method receives validated, and the chips that
//! say what it keeps.

use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use crate::action::{Input, InputField};
use crate::form::{FieldAccess, Form, Operation};
use crate::resource::BoxFuture;
use crate::schema;
use crate::table::FilterValue;

/// A chip above the list that says what a custom filter keeps, which the filter's
/// [`indicators`](crate::table::QueryFilter::indicators) give for its input.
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

    /// Lets the user remove the chip, which clears `field` of the filter's form and keeps its other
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

/// The form of a custom filter, which a [`QueryFilter`](crate::table::QueryFilter)'s
/// [`schema`](crate::table::QueryFilter::schema) builds over its input.
pub trait FilterForm: Send + Sync {
    /// The form's schema.
    fn to_schema(&self) -> schema::Form;

    /// Whether `value`, the filter's value in the query string, is valid for the form's fields.
    fn is_valid<'a>(&'a self, value: &'a FilterValue) -> BoxFuture<'a, bool>;

    /// Whether `value` decodes as the form's input.
    fn decodes(&self, value: &FilterValue) -> bool;

    /// The chips that say what `value`, a valid value, keeps.
    fn indicators(&self, value: &FilterValue) -> Vec<schema::FilterIndicator>;
}

type BoxIndicators<I> = Box<dyn Fn(&I) -> Vec<Indicator> + Send + Sync>;

/// The form of a custom filter over the input `I`.
pub(crate) struct InputForm<I> {
    form: Form<I>,
    indicators: Option<BoxIndicators<I>>,
}

impl<I: Input> InputForm<I> {
    pub(crate) fn new(form: Form<I>) -> Self {
        Self { form, indicators: None }
    }

    pub(crate) fn set_indicators(&mut self, indicators: impl Fn(&I) -> Vec<Indicator> + Send + Sync + 'static) {
        self.indicators = Some(Box::new(indicators));
    }
}

/// The values of a filter's fields as its form reads them, typed as each field's type takes them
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
    fn to_schema(&self) -> schema::Form {
        self.form.to_schema()
    }

    fn is_valid<'a>(&'a self, value: &'a FilterValue) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let Some(values) = values::<I>(value) else {
                return Ok(false);
            };
            let (states, mut values) =
                match self
                    .form
                    .resolve(Operation::Create, values, None, &FieldAccess::default(), &[])
                {
                    Ok(resolved) => resolved,
                    Err(_) => return Ok(false),
                };
            let unique = |_| -> Rule { unreachable!("a filter's form has no unique field") };
            match self
                .form
                .validate_resolved(Operation::Create, &states, &mut values, Rules::new(), unique)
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
        match (&self.indicators, input::<I>(value)) {
            (Some(indicators), Some(input)) => indicators(&input).iter().map(Indicator::to_schema).collect(),
            _ => Vec::new(),
        }
    }
}
