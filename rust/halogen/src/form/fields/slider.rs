use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};
use schemars::Schema;
use serde::Serialize;
use serde_json::{Value, json};

use crate::form::word;
use crate::form::{DefaultWith, Field, FormValue, RuleKind, SchemaError, field};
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
    spec: SliderSpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct SliderSpec {
    field: Field,
    range: bool,
    bounds: Arc<Mutex<[f64; 2]>>,
    step: Option<f64>,
    value_json_schema: fn() -> Schema,
}

impl<M, V> std::fmt::Debug for Slider<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Slider")
            .field("range", &self.spec.range)
            .finish_non_exhaustive()
    }
}

impl<M, V: SliderValue> Slider<M, V> {
    /// A slider that writes `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: FormValue,
    {
        let mut field = Field::of(&column, <V as SliderValue>::NULLABLE);
        if !V::RANGE {
            field.rules_mut().set_number();
        }
        field.set_json_schema(V::json_schema);
        let bounds = Arc::new(Mutex::new([0.0, 100.0]));
        let rule = Bounds {
            bounds: Arc::clone(&bounds),
            range: V::RANGE,
        };
        field.rules_mut().add(RuleKind::SliderBounds, Rule::custom(rule));
        let mut slider = Self {
            spec: SliderSpec {
                field,
                range: V::RANGE,
                bounds,
                step: None,
                value_json_schema: V::json_schema,
            },
            model: PhantomData,
        };
        slider.spec.settle_json_bounds();
        slider
    }

    /// Sets the value that the create page starts with for the user who opens it, which `default`
    /// gives, or the low and the high end of a range, as in `default_with(async |_: &User| Ok(10))`
    /// and `Ok([10, 40])`. A create also writes it when the input leaves the field out.
    ///
    /// A value that isn't one the column takes is a server error when the page opens. An error of
    /// `default` answers the page.
    pub fn default_with<U, N>(
        mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = N> + Send + Sync + 'static,
    ) -> Self
    where
        U: Send + Sync + 'static,
        N: Serialize,
        V: FormValue,
    {
        self.spec.field.set_default_with(default, |value| {
            serde_json::to_value(value)
                .ok()
                .filter(|value| V::decode(value.clone()).is_some())
        });
        self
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
        self.spec.step = number(step);
        self
    }

    fn bound(mut self, end: usize, value: V::Number) -> Self {
        if let Some(value) = number(value) {
            self.spec.bounds.lock().unwrap_or_else(|poisoned| poisoned.into_inner())[end] = value;
            self.spec.settle_json_bounds();
        }
        self
    }
}

pub(crate) fn json_bound(bound: f64) -> Value {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "a whole number that a JavaScript number holds"
    )]
    if bound.fract() == 0.0 && bound.abs() < 2f64.powi(53) {
        json!(bound as i64)
    } else {
        json!(bound)
    }
}

impl SliderSpec {
    fn settle_json_bounds(&mut self) {
        let [min, max] = *self.bounds.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        self.field
            .set_option_problem((min >= max).then(|| SchemaError::EmptySlider {
                field: [self.field.name()],
                min: min.to_string(),
                max: max.to_string(),
            }));
        let (min, max) = (json_bound(min), json_bound(max));
        self.field
            .set_lowest(if self.range { json!([min, max]) } else { min.clone() });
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

field!(Slider<V>, SliderSpec);

fn number(value: impl Into<serde_json::Value>) -> Option<f64> {
    value.into().as_f64()
}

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
                Message::new(word("validation.range_within").await)
            } else {
                Message::new(word("validation.between.numeric").await)
            };
            return Err(field.reject(message.with("min", min.to_string()).with("max", max.to_string())));
        }
        match values[..] {
            [low, high] if self.range && low > high => {
                let message = Message::new(word("validation.range_order").await);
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
    use crate::form::{Form, FormComponentSpec, FormValue, Operation};
    use crate::model_column::fixtures::Post;

    fn errors(form: &Form<Post>, name: &str, value: Value) -> Vec<String> {
        let input = serde_json::Map::from_iter([(name.to_owned(), value)]);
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
    fn a_slider_moves_within_its_bounds_and_the_server_holds_them() {
        let slider = Slider::new(Post::VIEWS)
            .min_value(10)
            .max_value(50)
            .step(5)
            .label("Volume");
        let schema = serde_json::to_value(slider.spec.to_schema()).unwrap();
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
    fn a_slider_with_nowhere_to_slide_is_a_problem_whichever_bound_comes_first() {
        let check = |slider: Slider<Post, _>| Form::<Post>::new().components((slider,)).spec.check(&[]);
        assert_eq!(check(Slider::new(Post::VIEWS).min_value(150).max_value(200)), Ok(()));
        assert_eq!(
            check(Slider::new(Post::VIEWS).min_value(100)).unwrap_err().to_string(),
            "`views` slides from 100 to 100: set a `min_value` below its `max_value`"
        );
    }

    #[test]
    fn a_range_writes_a_pair_in_order() {
        let range = Slider::new(Post::PRICES).max_value(500.0).label("Prices");
        let schema = serde_json::to_value(range.spec.to_schema()).unwrap();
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
