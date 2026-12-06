use std::marker::PhantomData;

use crate::form::{Field, field};
use crate::model_column::{ModelColumn, Text};
use crate::schema;

/// A color input, bound to a text column that stores the color as hex, such as `#f59e0b`. It
/// requires a hex color, which the browser checks too.
///
/// ```ignore
/// ColorPicker::new(Category::color).default("#6366f1")
/// ```
pub struct ColorPicker<M> {
    field: Field,
    model: PhantomData<fn() -> M>,
}

impl<M> ColorPicker<M> {
    /// A color picker that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        let mut field = Field::of(&column, <C::Value as Text>::NULLABLE);
        field.rules_mut().hex_color();
        Self {
            field,
            model: PhantomData,
        }
    }

    /// Sets the color the create page starts with, which a create also writes when the input
    /// leaves the field out.
    pub fn default(mut self, color: impl Into<String>) -> Self {
        self.field.set_default(color.into().into());
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(|user: &User| user.accent.clone())`. A create also writes it when the input leaves
    /// the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens.
    pub fn default_with<U, S>(mut self, default: impl Fn(&U) -> S + Send + Sync + 'static) -> Self
    where
        U: Send + Sync + 'static,
        S: Into<String>,
    {
        self.field.set_default_with(default, |color| Some(color.into().into()));
        self
    }

    fn to_builtin(&self) -> schema::ColorPicker {
        schema::ColorPicker {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
        }
    }
}

field!(ColorPicker);

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::{Rule, ValidationError};
    use serde_json::{Map, Value, json};

    use super::*;
    use crate::form::{Form, FormComponent, Operation};
    use crate::model_column::fixtures::Post;

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn errors(value: Value) -> Vec<String> {
        let form = Form::<Post>::new().components((ColorPicker::new(Post::BODY),));
        let input = Map::from_iter([("body".to_owned(), value)]);
        let no_unique = |_| -> Rule { unreachable!("no field is unique") };
        match ready(form.rules(Operation::Edit, no_unique).validate(&input)) {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn a_color_picker_requires_a_hex_color() {
        for valid in [json!("#f59e0b"), json!("#FFF"), json!("#11223344"), Value::Null] {
            assert!(errors(valid.clone()).is_empty(), "{valid}");
        }
        for invalid in ["f59e0b", "#f59e0", "red", "rgb(0, 0, 0)"] {
            assert_eq!(
                errors(json!(invalid)),
                ["The body field must be a valid hexadecimal color."],
                "{invalid}"
            );
        }
    }

    #[test]
    fn a_color_picker_gives_the_browser_its_default_and_nullability() {
        let picker = ColorPicker::new(Post::BODY).default("#6366f1");
        assert_eq!(
            serde_json::to_value(FormComponent::<Post>::to_schema(&picker)).unwrap(),
            json!({
                "component": "ColorPicker",
                "name": "body",
                "label": "Body",
                "required": false,
                "default": "#6366f1",
                "nullable": true,
            })
        );
        let title = serde_json::to_value(FormComponent::<Post>::to_schema(&ColorPicker::new(Post::TITLE))).unwrap();
        assert!(title.get("nullable").is_none());
    }
}
