use std::marker::PhantomData;

use laravel::time::civil;
use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};

use crate::form::input::is_date;
use crate::form::{Field, field};
use crate::model_column::ModelColumn;
use crate::schema;

/// A column type that `DatePicker` can edit: a calendar date.
#[diagnostic::on_unimplemented(
    message = "a date picker can't edit a column of type `{Self}`",
    label = "this column isn't a `civil::Date`",
    note = "`DatePicker` takes a `civil::Date` or `Option<civil::Date>` column; use `DateTimePicker` for `Timestamp`"
)]
pub trait CalendarDate {
    /// Whether the column takes `null`, which an empty input then writes.
    const NULLABLE: bool;
}

impl CalendarDate for civil::Date {
    const NULLABLE: bool = false;
}

impl CalendarDate for Option<civil::Date> {
    const NULLABLE: bool = true;
}

/// A date input, bound to a `civil::Date` column or an `Option` of one. It sends the date as
/// `YYYY-MM-DD`, which no time zone shifts, and an empty input sends `null`.
pub struct DatePicker<M> {
    field: Field,
    min_date: Option<civil::Date>,
    max_date: Option<civil::Date>,
    model: PhantomData<fn() -> M>,
}

impl<M> DatePicker<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: CalendarDate,
    {
        let mut field = Field::new(column.name(), <C::Value as CalendarDate>::NULLABLE);
        field.rules_mut().add(Rule::date());
        Self {
            field,
            min_date: None,
            max_date: None,
            model: PhantomData,
        }
    }

    /// Sets the date the create page starts with, which a create also writes when the input leaves
    /// the field out. A required column needs one, unless the field is required on create.
    pub fn default(mut self, date: civil::Date) -> Self {
        self.field.set_default(date.to_string().into());
        self
    }

    /// Rejects dates before `date`. The browser's picker doesn't offer them either. Each call adds a
    /// bound, so the latest of them holds.
    pub fn min_date(mut self, date: civil::Date) -> Self {
        self.min_date = self.min_date.max(Some(date));
        self.field.rules_mut().add(Rule::custom(Bound::Min(date)));
        self
    }

    /// Rejects dates after `date`. The browser's picker doesn't offer them either. Each call adds a
    /// bound, so the earliest of them holds.
    pub fn max_date(mut self, date: civil::Date) -> Self {
        self.max_date = Some(self.max_date.map_or(date, |max| max.min(date)));
        self.field.rules_mut().add(Rule::custom(Bound::Max(date)));
        self
    }

    fn to_builtin(&self) -> schema::DatePicker {
        schema::DatePicker {
            field: self.field.base(),
            min_date: self.min_date.map(|date| date.to_string()),
            max_date: self.max_date.map(|date| date.to_string()),
        }
    }
}

field!(DatePicker);

/// The earliest or latest date a picker accepts. laravel-rust's `after_or_equal` and
/// `before_or_equal` compare with another field, never with a literal date. Input that isn't a date
/// is left for the `date` rule to reject.
#[derive(Debug, Clone, Copy)]
enum Bound {
    Min(civil::Date),
    Max(civil::Date),
}

impl ValidationRule for Bound {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let Some(InputValue::String(text)) = field.value else {
            return Ok(());
        };
        let Some(date) = is_date(text).then(|| text.parse::<civil::Date>().ok()).flatten() else {
            return Ok(());
        };
        match *self {
            Self::Min(min) if date < min => Err(field.reject(
                Message::new("The :attribute field must be a date after or equal to :date.")
                    .with("date", min.to_string()),
            )),
            Self::Max(max) if date > max => Err(field.reject(
                Message::new("The :attribute field must be a date before or equal to :date.")
                    .with("date", max.to_string()),
            )),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::ValidationError;
    use serde_json::{Value, json};

    use super::*;
    use crate::form::{Form, FormComponent, Operation};
    use crate::model_column::fixtures::Post;

    fn schema(picker: DatePicker<Post>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&picker)).unwrap()
    }

    /// The errors of `input`, validated without waiting, as rules without the database don't.
    fn errors(form: &Form<Post>, input: Value) -> Vec<String> {
        let Value::Object(input) = input else { unreachable!() };
        let rules = form.rules(Operation::Edit, |_| -> Rule { unreachable!("no field is unique") });
        let mut validation = pin!(rules.validate(&input));
        let Poll::Ready(result) = validation.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
            panic!("validation waited");
        };
        match result {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn a_date_column_is_nullable_when_optional() {
        let expires = DatePicker::new(Post::EXPIRES_ON);
        assert!(expires.field.is_nullable());
        let expires = schema(expires);
        assert_eq!(expires["component"], json!("DatePicker"));
        assert_eq!(expires["label"], json!("Expires on"));
        assert_eq!(expires.get("minDate"), None);
    }

    #[test]
    fn bounds_hint_the_strictest_dates() {
        let picker = DatePicker::new(Post::EXPIRES_ON)
            .min_date(civil::date(2026, 1, 1))
            .min_date(civil::date(2025, 1, 1))
            .max_date(civil::date(2026, 12, 31))
            .max_date(civil::date(2027, 6, 30))
            .default(civil::date(2026, 6, 1));
        let picker = schema(picker);
        assert_eq!(picker["minDate"], json!("2026-01-01"));
        assert_eq!(picker["maxDate"], json!("2026-12-31"));
        assert_eq!(picker["default"], json!("2026-06-01"));
    }

    #[test]
    fn dates_are_validated_within_the_bounds() {
        let form = Form::<Post>::new().components((DatePicker::new(Post::EXPIRES_ON)
            .label("Expiry")
            .min_date(civil::date(2026, 1, 1))
            .max_date(civil::date(2026, 12, 31)),));
        for valid in [json!("2026-01-01"), json!("2026-12-31"), json!(null)] {
            assert_eq!(errors(&form, json!({ "expires_on": valid })), Vec::<String>::new());
        }
        assert_eq!(
            errors(&form, json!({ "expires_on": "2025-12-31" })),
            ["The expiry field must be a date after or equal to 2026-01-01."]
        );
        assert_eq!(
            errors(&form, json!({ "expires_on": "2027-01-01" })),
            ["The expiry field must be a date before or equal to 2026-12-31."]
        );
        for invalid in ["2026-02-30", "2026-06-01T00:00:00Z", "01/06/2026"] {
            assert_eq!(
                errors(&form, json!({ "expires_on": invalid })),
                ["The expiry field must be a valid date."],
                "{invalid}"
            );
        }
    }
}
