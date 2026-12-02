use std::marker::PhantomData;

use laravel::validation::Rule;
use serde_json::{Number, Value};

use crate::form::{Field, field};
use crate::model_column::{ModelColumn, Numeric};
use crate::schema;

/// A number input, bound to an integer or float column, or an `Option` of one. Bounds, steps and
/// the default are written in the column's own number type: `.min(0)` on an `i32` column, `.min(0.0)`
/// on an `f64` one.
///
/// An integer column takes whole numbers only, and so does a float column made [`integer`](Self::integer).
/// The browser sends the value as a JSON number, and an empty input as `null`.
pub struct NumberInput<M, V> {
    field: Field,
    integer: bool,
    min: Option<Number>,
    max: Option<Number>,
    step: Option<Number>,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> NumberInput<M, V> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Numeric<Number = V>,
    {
        let integer = <C::Value as Numeric>::INTEGER;
        let mut field = Field::new(column.name(), <C::Value as Numeric>::NULLABLE);
        if integer {
            field.rules_mut().integer();
        } else {
            field.rules_mut().numeric();
        }
        Self {
            field,
            integer,
            min: None,
            max: None,
            step: None,
            model: PhantomData,
        }
    }

    /// Requires a whole number, as an integer column always does, and steps by 1.
    pub fn integer(mut self) -> Self {
        if !self.integer {
            self.integer = true;
            self.field.rules_mut().integer();
        }
        self
    }

    pub fn is_integer(&self) -> bool {
        self.integer
    }

    fn to_builtin(&self) -> schema::NumberInput {
        schema::NumberInput {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            integer: self.integer,
            min: self.min.clone(),
            max: self.max.clone(),
            step: self.step.clone(),
        }
    }
}

impl<M, V> NumberInput<M, V>
where
    V: Copy + Into<laravel::validation::Number> + Into<Value>,
{
    /// Requires a number of at least `min`.
    pub fn min(mut self, min: V) -> Self {
        self.min = json_number(min);
        self.field.rules_mut().add(Rule::min_value(min));
        self
    }

    /// Requires a number of at most `max`.
    pub fn max(mut self, max: V) -> Self {
        self.max = json_number(max);
        self.field.rules_mut().add(Rule::max_value(max));
        self
    }

    /// Sets the interval that the input's arrows step by, such as `0.01` for money. Only the browser
    /// checks it: add `rule(Rule::multiple_of(..))` for the server to.
    pub fn step(mut self, step: V) -> Self {
        self.step = json_number(step);
        self
    }

    /// Sets the value the create page starts with, which a create also writes when the input leaves
    /// the field out. A required column needs one, unless the field is required on create.
    pub fn default(mut self, value: V) -> Self {
        self.field.set_default(value.into());
        self
    }
}

field!(NumberInput<V>);

/// A NaN or infinite float has no JSON number, so it gives no hint.
fn json_number(value: impl Into<Value>) -> Option<Number> {
    match value.into() {
        Value::Number(number) => Some(number),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use serde_json::json;

    use super::*;
    use crate::form::{Form, FormComponent, Operation};
    use crate::model_column::fixtures::Post;

    struct Column<T>(&'static str, PhantomData<T>);

    impl<T> ModelColumn<Post> for Column<T> {
        type Value = T;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    const VIEWS: Column<i32> = Column("views", PhantomData);
    const RATING: Column<Option<f64>> = Column("rating", PhantomData);

    fn schema<V>(input: NumberInput<Post, V>) -> Value
    where
        NumberInput<Post, V>: FormComponent<Post>,
    {
        serde_json::to_value(FormComponent::<Post>::to_schema(&input)).unwrap()
    }

    /// Whether `form` accepts `value` for `name`, as validation without database rules runs at once.
    fn accepts(form: &Form<Post>, name: &str, value: Value) -> bool {
        let Value::Object(input) = json!({ name: value }) else {
            unreachable!()
        };
        let mut future = pin!(form.validate(Operation::Edit, input, None, |_| Rule::required()));
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(result) => result.is_ok(),
            Poll::Pending => unreachable!("validation without database rules never waits"),
        }
    }

    #[test]
    fn the_column_type_decides_integer_or_decimal() {
        let views = NumberInput::new(VIEWS);
        assert!(views.is_integer() && !views.field.is_nullable());
        assert_eq!(
            schema(views),
            json!({ "component": "NumberInput", "name": "views", "label": "Views", "required": false, "integer": true })
        );

        let rating = NumberInput::new(RATING);
        assert!(!rating.is_integer() && rating.field.is_nullable());
        let rating = schema(rating);
        assert_eq!((rating.get("integer"), &rating["nullable"]), (None, &json!(true)));
        assert_eq!(schema(NumberInput::new(RATING).integer())["integer"], json!(true));
    }

    #[test]
    fn bounds_and_steps_are_hinted_in_the_columns_number_type() {
        let views = schema(NumberInput::new(VIEWS).min(0).max(1_000).step(10).default(5));
        assert_eq!(
            (&views["min"], &views["max"], &views["step"], &views["default"]),
            (&json!(0), &json!(1_000), &json!(10), &json!(5))
        );
        let rating = schema(NumberInput::new(RATING).min(0.5).max(f64::NAN).step(0.5));
        assert_eq!((&rating["min"], &rating["step"]), (&json!(0.5), &json!(0.5)));
        assert!(rating.get("max").is_none());
    }

    #[test]
    fn the_server_checks_the_type_and_the_bounds() {
        let form = Form::<Post>::new().components((
            NumberInput::new(VIEWS).min(1).max(10),
            NumberInput::new(RATING).max(5.0),
        ));
        for (value, valid) in [
            (json!(1), true),
            (json!("10"), true),
            (json!(0), false),
            (json!(11), false),
            (json!(2.5), false),
            (json!("many"), false),
        ] {
            assert_eq!(accepts(&form, "views", value.clone()), valid, "views {value}");
        }
        for (value, valid) in [
            (json!(4.5), true),
            (json!(null), true),
            (json!(5.5), false),
            (json!("NaN"), false),
        ] {
            assert_eq!(accepts(&form, "rating", value.clone()), valid, "rating {value}");
        }

        let whole = Form::<Post>::new().components((NumberInput::new(RATING).integer(),));
        assert!(accepts(&whole, "rating", json!(4)));
        assert!(!accepts(&whole, "rating", json!(4.5)));
    }
}
