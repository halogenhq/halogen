use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::civil;
use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};

use super::date_time_picker::{OnSteps, Steps, Unit};
use crate::form::word;
use crate::form::{Field, FormDefaults, FormValue, RuleKind, field};
use crate::model_column::{ModelColumn, Time};
use crate::schema;

/// A time of day input, bound to a `civil::Time` column or an `Option` of one: segments for the
/// hours, the minutes and the seconds that the keyboard types and steps, or with a
/// [`minutes_step`](Self::minutes_step), a list of the times it allows, or with
/// [`native`](Self::native), the browser's own input. The browser sends the time as `HH:MM:SS`, or
/// `HH:MM` without seconds, which no time zone shifts. An empty input sends `null`.
///
/// ```ignore
/// TimePicker::new(AgendaItem::starts_at).minutes_step(5).min_time(civil::time(8, 0, 0, 0))
/// ```
pub struct TimePicker<M> {
    spec: TimePickerSpec,
    model: PhantomData<fn() -> M>,
}

struct TimePickerSpec {
    field: Field,
    seconds: Option<bool>,
    native: bool,
    min_time: Option<civil::Time>,
    max_time: Option<civil::Time>,
    steps: Arc<Steps>,
}

impl<M> std::fmt::Debug for TimePicker<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TimePicker")
            .field("seconds", &self.spec.seconds)
            .field("native", &self.spec.native)
            .finish_non_exhaustive()
    }
}

impl<M> TimePicker<M> {
    /// A time picker that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Time,
    {
        let mut field = Field::of(&column, <C::Value as Time>::NULLABLE);
        field.set_json_schema(<civil::Time as FormValue>::json_schema);
        Self {
            spec: TimePickerSpec {
                field,
                seconds: None,
                native: false,
                min_time: None,
                max_time: None,
                steps: Arc::default(),
            },
            model: PhantomData,
        }
    }

    /// Sets the time the create page starts with, which a create also writes when the input
    /// leaves the field out.
    pub fn default(mut self, time: civil::Time) -> Self {
        self.spec.field.set_default(time.to_string().into());
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(|user: &User| user.opens_at)`. A create also writes it when the input leaves
    /// the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens.
    pub fn default_with<U: Send + Sync + 'static>(
        mut self,
        default: impl Fn(&U) -> civil::Time + Send + Sync + 'static,
    ) -> Self {
        self.spec
            .field
            .set_default_with(default, |time| Some(time.to_string().into()));
        self
    }

    /// Picks hours and minutes only. The time written then has no seconds.
    pub fn without_seconds(mut self) -> Self {
        self.spec.seconds = Some(false);
        self
    }

    /// Picks the seconds too, even when the panel's [`FormDefaults`] leave them out, which they don't
    /// unless told to.
    pub fn seconds(mut self) -> Self {
        self.spec.seconds = Some(true);
        self
    }

    /// Shows the browser's own time input, which the browser draws and words in its own way. It
    /// takes the bounds, but not the steps' list, which the server still checks.
    pub fn native(mut self) -> Self {
        self.spec.native = true;
        self
    }

    /// Rejects times before `time`. The input offers none of them either.
    pub fn min_time(mut self, time: civil::Time) -> Self {
        self.spec.min_time = Some(time);
        let rule = TimeBound(Limit::Min(time));
        self.spec
            .field
            .rules_mut()
            .replace(RuleKind::MinTime, Rule::custom(rule));
        self
    }

    /// Rejects times after `time`, as [`min_time`](Self::min_time) rejects times before it.
    pub fn max_time(mut self, time: civil::Time) -> Self {
        self.spec.max_time = Some(time);
        let rule = TimeBound(Limit::Max(time));
        self.spec
            .field
            .rules_mut()
            .replace(RuleKind::MaxTime, Rule::custom(rule));
        self
    }

    /// Lets the time's minute be a multiple of `step` only, such as every five minutes with `5`.
    /// The input then lists the times that the step allows, in whole minutes, and the server rejects
    /// any other.
    ///
    /// # Panics
    ///
    /// When `step` isn't from 1 to 59, so that the panel fails to boot.
    #[track_caller]
    pub fn minutes_step(mut self, step: u8) -> Self {
        self.spec.steps.set(Unit::Minutes, &self.spec.field, step);
        if Arc::strong_count(&self.spec.steps) == 1 {
            let rule = OnSteps {
                steps: Arc::clone(&self.spec.steps),
                zone: None,
            };
            self.spec
                .field
                .rules_mut()
                .add_own(RuleKind::MultipleOf, Rule::custom(rule));
        }
        self
    }
}

impl TimePickerSpec {
    fn to_builtin(&self) -> schema::TimePicker {
        let seconds = self.seconds.unwrap_or_else(|| FormDefaults::current().has_seconds());
        schema::TimePicker {
            field: self.field.base(),
            without_seconds: !self.steps.shows_seconds(seconds),
            native: self.native,
            min_time: self.min_time.map(|time| time.to_string()),
            max_time: self.max_time.map(|time| time.to_string()),
            minutes_step: self.steps.get(Unit::Minutes),
        }
    }
}

field!(TimePicker, TimePickerSpec);

#[derive(Debug, Clone, Copy)]
enum Limit {
    Min(civil::Time),
    Max(civil::Time),
}

// Input that is no time is left for the column to reject.
#[derive(Debug, Clone, Copy)]
struct TimeBound(Limit);

impl ValidationRule for TimeBound {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let Some(time) = field
            .value
            .and_then(InputValue::as_str)
            .and_then(|text| text.parse::<civil::Time>().ok())
        else {
            return Ok(());
        };
        match self.0 {
            Limit::Min(min) if time < min => {
                Err(field
                    .reject(Message::new(word("validation.time_after_or_equal").await).with("time", min.to_string())))
            }
            Limit::Max(max) if time > max => {
                Err(field
                    .reject(Message::new(word("validation.time_before_or_equal").await).with("time", max.to_string())))
            }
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
    use crate::form::{Form, FormComponentSpec, FormValue, Operation};
    use crate::model_column::fixtures::Post;

    fn schema(picker: &TimePicker<Post>) -> Value {
        serde_json::to_value(picker.spec.to_schema()).unwrap()
    }

    fn errors(form: &Form<Post>, value: Value) -> Vec<String> {
        let Value::Object(input) = json!({ "starts_at": value }) else {
            unreachable!()
        };
        let rules = form
            .spec
            .rules(Operation::Edit, |_| -> Rule { unreachable!("no field is unique") });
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
    fn a_time_picker_starts_with_a_time_its_column_takes() {
        let picker = TimePicker::new(Post::STARTS_AT)
            .default(civil::time(18, 30, 0, 0))
            .without_seconds();
        let schema = schema(&picker);
        assert_eq!(schema["component"], json!("TimePicker"));
        assert_eq!(schema["default"], json!("18:30:00"));
        assert_eq!(schema["withoutSeconds"], json!(true));
        assert!(civil::Time::decode(schema["default"].clone()).is_some());
        assert!(!picker.spec.field.is_nullable());
        assert!(TimePicker::<Post>::new(Post::ENDS_AT).spec.field.is_nullable());
    }

    #[test]
    fn a_minutes_step_lists_whole_minutes_and_rejects_the_times_between() {
        let picker = TimePicker::new(Post::STARTS_AT).seconds().minutes_step(5).native();
        let picked = schema(&picker);
        assert_eq!(
            (&picked["minutesStep"], &picked["withoutSeconds"]),
            (&json!(5), &json!(true))
        );
        assert_eq!(picked["native"], json!(true));

        let form = Form::<Post>::new().components((picker.label("Slot"),));
        for valid in ["18:35", "18:35:00", "00:00:00"] {
            assert_eq!(errors(&form, json!(valid)), Vec::<String>::new(), "{valid}");
        }
        assert_eq!(
            errors(&form, json!("18:37")),
            ["The slot field's minutes must be a multiple of 5."]
        );
        assert_eq!(
            errors(&form, json!("18:35:10")),
            ["The slot field must be a time in whole minutes."]
        );
    }

    #[test]
    fn the_bounds_hint_the_strictest_times_and_reject_the_others() {
        let picker = TimePicker::new(Post::STARTS_AT)
            .min_time(civil::time(8, 0, 0, 0))
            .min_time(civil::time(7, 0, 0, 0))
            .max_time(civil::time(18, 0, 0, 0));
        let bounded = schema(&picker);
        assert_eq!(
            (&bounded["minTime"], &bounded["maxTime"]),
            (&json!("08:00:00"), &json!("18:00:00"))
        );

        let form = Form::<Post>::new().components((picker.label("Slot"),));
        for valid in ["08:00", "12:30:15", "18:00:00"] {
            assert_eq!(errors(&form, json!(valid)), Vec::<String>::new(), "{valid}");
        }
        assert_eq!(
            errors(&form, json!("07:59")),
            ["The slot field must be a time after or equal to 08:00:00."]
        );
        assert_eq!(
            errors(&form, json!("18:00:01")),
            ["The slot field must be a time before or equal to 18:00:00."]
        );
    }

    #[test]
    #[should_panic(expected = "the `starts_at` picker's minutes step is 60, which isn't from 1 to 59")]
    fn a_step_is_less_than_its_unit() {
        let _ = TimePicker::<Post>::new(Post::STARTS_AT).minutes_step(60);
    }

    #[test]
    fn a_second_bound_replaces_the_first() {
        let bounded = TimePicker::new(Post::STARTS_AT)
            .min_time(civil::time(9, 0, 0, 0))
            .min_time(civil::time(7, 0, 0, 0))
            .max_time(civil::time(10, 0, 0, 0))
            .max_time(civil::time(12, 0, 0, 0));
        assert_eq!(schema(&bounded)["minTime"], json!("07:00:00"));
        assert_eq!(schema(&bounded)["maxTime"], json!("12:00:00"));
        let form = Form::<Post>::new().components((bounded,));
        assert_eq!(errors(&form, json!("08:00")), Vec::<String>::new());
        assert_eq!(errors(&form, json!("11:00")), Vec::<String>::new());
        assert_eq!(errors(&form, json!("06:00")).len(), 1);
    }
}
