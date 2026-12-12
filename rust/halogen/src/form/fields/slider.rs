use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};
use schemars::Schema;
use serde_json::{Value, json};

use crate::form::{Field, FormValue, RuleKind, field};
use crate::model_column::{ModelColumn, SliderValue};
use crate::schema;

/// A slider bound to a number column, whose thumb moves from [`min_value`](Self::min_value) to
/// [`max_value`](Self::max_value), 0 to 100 unless they set others. On a `Json<[T; 2]>` column it is
/// a range, with a thumb for the low end and one for the high end, and writes the pair as a JSON
/// array. The server rejects a value outside the bounds, and a range whose low end is above its high
/// end.
///
/// ```ignore
/// Slider::new(Product::discount).max_value(50).step(5)
/// ```
pub struct Slider<M, V> {
    field: Field,
    range: bool,
    /// The bounds, which the bounds' rule shares.
    bounds: Arc<Mutex<[f64; 2]>>,
    step: Option<f64>,
    /// The JSON Schema of the column's value, whose numbers the bounds then narrow.
    value_json_schema: fn() -> Schema,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> std::fmt::Debug for Slider<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Slider")
            .field("range", &self.range)
            .finish_non_exhaustive()
    }
}

impl<M, V: SliderValue> Slider<M, V> {
    /// A slider that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: FormValue,
    {
        let mut field = Field::of(&column, <V as SliderValue>::NULLABLE);
        field.set_json_schema(V::json_schema);
        let bounds = Arc::new(Mutex::new([0.0, 100.0]));
        let rule = Bounds {
            bounds: Arc::clone(&bounds),
            range: V::RANGE,
        };
        field.rules_mut().add(RuleKind::SliderBounds, Rule::custom(rule));
        let mut slider = Self {
            field,
            range: V::RANGE,
            bounds,
            step: None,
            value_json_schema: V::json_schema,
            model: PhantomData,
        };
        slider.settle_json_bounds();
        slider
    }

    /// Sets the lowest value, which the server requires too.
    pub fn min_value(self, min: V::Number) -> Self {
        self.bound(0, min)
    }

    /// Sets the highest value, which the server requires too.
    pub fn max_value(self, max: V::Number) -> Self {
        self.bound(1, max)
    }

    /// Sets the amount each move of a thumb adds or takes away, such as `5`, from the lowest value
    /// up. Only the slider keeps to it.
    pub fn step(mut self, step: V::Number) -> Self {
        self.step = number(step);
        self
    }

    fn bound(mut self, end: usize, value: V::Number) -> Self {
        if let Some(value) = number(value) {
            self.bounds.lock().unwrap_or_else(|poisoned| poisoned.into_inner())[end] = value;
            self.settle_json_bounds();
        }
        self
    }
}

impl<M, V> Slider<M, V> {
    /// Gives the field's JSON Schema the bounds, on its value or on each end of its range.
    fn settle_json_bounds(&mut self) {
        let [min, max] = *self.bounds.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let (min, max) = (json_bound(min), json_bound(max));
        let rules = self.field.rules_mut();
        if !self.range {
            rules.json_keyword("minimum", min);
            rules.json_keyword("maximum", max);
            return;
        }
        let value = (self.value_json_schema)();
        let mut end = value
            .get("prefixItems")
            .and_then(|ends| ends.get(0))
            .cloned()
            .unwrap_or_else(|| json!({}));
        end["minimum"] = min;
        end["maximum"] = max;
        rules.json_keyword("prefixItems", json!([end, end]));
    }
}

/// A bound as JSON, a whole number without its fraction.
fn json_bound(bound: f64) -> Value {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "a whole number that a JavaScript number holds"
    )]
    match bound.fract() == 0.0 && bound.abs() < 2f64.powi(53) {
        true => json!(bound as i64),
        false => json!(bound),
    }
}

impl<M, V> Slider<M, V> {
    fn to_builtin(&self) -> schema::Slider {
        let [min_value, max_value] = *self.bounds.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        schema::Slider {
            field: self.field.base(),
            min_value,
            max_value,
            step: self.step,
            range: self.range,
            nullable: self.field.is_nullable(),
        }
    }
}

field!(Slider<V>);

fn number(value: impl Into<serde_json::Value>) -> Option<f64> {
    value.into().as_f64()
}

/// The bounds of a slider's value, or of both ends of its range, which must be in order. Input that
/// is no number is left for the column to reject.
#[derive(Debug, Clone)]
struct Bounds {
    bounds: Arc<Mutex<[f64; 2]>>,
    range: bool,
}

impl Bounds {
    fn number(value: &InputValue) -> Option<f64> {
        match value.as_number() {
            Some(number) => number.as_f64(),
            None => value.as_str().and_then(|text| text.trim().parse().ok()),
        }
    }
}

impl ValidationRule for Bounds {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let [min, max] = *self.bounds.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let values: Vec<f64> = match (self.range, field.value) {
            (false, Some(value)) => Self::number(value).into_iter().collect(),
            (true, Some(value)) => match value.as_array() {
                Some(ends) => ends.iter().filter_map(Self::number).collect(),
                None => return Ok(()),
            },
            _ => return Ok(()),
        };
        if values.iter().any(|value| !(min..=max).contains(value)) {
            let message = if self.range {
                Message::new("The :attribute field must be a range within :min and :max.")
            } else {
                Message::new("The :attribute field must be between :min and :max.")
            };
            return Err(field.reject(message.with("min", min.to_string()).with("max", max.to_string())));
        }
        match values[..] {
            [low, high] if self.range && low > high => {
                let message = Message::new("The :attribute field's low end must not be above its high end.");
                Err(field.reject(message))
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::db::Json;
    use laravel::validation::ValidationError;
    use serde_json::{Value, json};

    use super::*;
    use crate::form::{Form, FormComponent, FormValue, Operation};
    use crate::model_column::fixtures::Post;

    /// The errors of `value` for the `name` field of `form`, validated without waiting.
    fn errors(form: &Form<Post>, name: &str, value: Value) -> Vec<String> {
        let input = serde_json::Map::from_iter([(name.to_owned(), value)]);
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
    fn a_slider_moves_within_its_bounds_and_the_server_holds_them() {
        let slider = Slider::new(Post::VIEWS)
            .min_value(10)
            .max_value(50)
            .step(5)
            .label("Volume");
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&slider)).unwrap();
        assert_eq!(schema["component"], json!("Slider"));
        assert_eq!((&schema["minValue"], &schema["maxValue"]), (&json!(10.0), &json!(50.0)));
        assert_eq!(schema["step"], json!(5.0));
        assert!(schema.get("range").is_none());

        let form = Form::<Post>::new().components((slider,));
        for valid in [json!(10), json!(35), json!("50")] {
            assert_eq!(errors(&form, "views", valid.clone()), Vec::<String>::new(), "{valid}");
        }
        assert_eq!(
            errors(&form, "views", json!(55)),
            ["The volume field must be between 10 and 50."]
        );
    }

    #[test]
    fn a_range_writes_a_pair_in_order() {
        let range = Slider::new(Post::PRICES).max_value(500.0).label("Prices");
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&range)).unwrap();
        assert_eq!((&schema["range"], &schema["minValue"]), (&json!(true), &json!(0.0)));

        let form = Form::<Post>::new().components((range,));
        assert_eq!(errors(&form, "prices", json!([20, 120])), Vec::<String>::new());
        assert_eq!(
            errors(&form, "prices", json!([120, 20])),
            ["The prices field's low end must not be above its high end."]
        );
        assert_eq!(
            errors(&form, "prices", json!([20, 600])),
            ["The prices field must be a range within 0 and 500."]
        );
        assert_eq!(
            <Json<[f64; 2]>>::decode(json!([20, 120.5])).map(|pair| pair.0),
            Some([20.0, 120.5])
        );
        assert!(<Json<[f64; 2]>>::decode(json!([20])).is_none());
    }
}
