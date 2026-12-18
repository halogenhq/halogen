use std::marker::PhantomData;

use laravel::validation::{self, Message, Rule, RuleError, ValidationRule};

use crate::form::word;
use crate::form::{Field, FormValue, field};
use crate::model_column::{ModelColumn, Text};
use crate::schema::{self, ColorFormat};

/// A color input, bound to a text column that stores the color as CSS text: hex by default, such as
/// `#f59e0b`, or the notation that [`format`](Self::format) chooses. It requires a color in that
/// notation, and the browser checks a hex one too. An empty input shows no color, and a nullable
/// column's input offers to clear it.
///
/// ```ignore
/// ColorPicker::new(Category::color).swatches(["#ef4444", "#f59e0b"]).default("#6366f1")
/// ```
pub struct ColorPicker<M> {
    spec: ColorPickerSpec,
    model: PhantomData<fn() -> M>,
}

struct ColorPickerSpec {
    field: Field,
    format: ColorFormat,
    alpha: bool,
    swatches: Vec<String>,
}

impl<M> std::fmt::Debug for ColorPicker<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ColorPicker")
            .field("alpha", &self.spec.alpha)
            .field("swatches", &self.spec.swatches)
            .finish_non_exhaustive()
    }
}

impl<M> ColorPicker<M> {
    /// A color picker that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        let mut field = Field::of(&column, <C::Value as Text>::NULLABLE);
        field.set_json_schema(<String as FormValue>::json_schema);
        field.rules_mut().hex_color();
        Self {
            spec: ColorPickerSpec {
                field,
                format: ColorFormat::Hex,
                alpha: false,
                swatches: Vec::new(),
            },
            model: PhantomData,
        }
    }

    /// Writes the color in `format`, such as `ColorFormat::Oklch` for `oklch(0.7686 0.1647 70.08)`,
    /// which the server requires.
    pub fn format(mut self, format: ColorFormat) -> Self {
        let rule = (format != ColorFormat::Hex).then(|| Rule::custom(Notation(format)));
        self.spec.field.rules_mut().color(rule);
        self.spec.format = format;
        self
    }

    /// Adds a slider that makes the color transparent, which the color's text then says.
    pub fn alpha(mut self) -> Self {
        self.spec.alpha = true;
        self
    }

    /// Offers `colors` to choose at once, such as a brand's palette, each as CSS text.
    pub fn swatches<T: Into<String>>(mut self, colors: impl IntoIterator<Item = T>) -> Self {
        self.spec.swatches = colors.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the color the create page starts with, which a create also writes when the input
    /// leaves the field out.
    pub fn default(mut self, color: impl Into<String>) -> Self {
        self.spec.field.set_default(color.into().into());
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
        self.spec
            .field
            .set_default_with(default, |color| Some(color.into().into()));
        self
    }
}

impl ColorPickerSpec {
    fn to_builtin(&self) -> schema::ColorPicker {
        schema::ColorPicker {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            format: (self.format != ColorFormat::Hex).then_some(self.format),
            alpha: self.alpha,
            swatches: self.swatches.clone(),
        }
    }
}

field!(ColorPicker, ColorPickerSpec);

#[derive(Debug, Clone, Copy)]
struct Notation(ColorFormat);

impl Notation {
    fn reads(self, text: &str) -> bool {
        let functions: &[&str] = match self.0 {
            ColorFormat::Hex => &["#"],
            ColorFormat::Rgb => &["rgb(", "rgba("],
            ColorFormat::Hsl => &["hsl(", "hsla("],
            ColorFormat::Oklch => &["oklch("],
        };
        let text = text.trim();
        functions.iter().any(|function| text.starts_with(function)) && csscolorparser::parse(text).is_ok()
    }
}

impl ValidationRule for Notation {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        match field.value {
            None => Ok(()),
            Some(value) if value.is_null() || value.as_str().is_some_and(|text| self.reads(text)) => Ok(()),
            _ => Err(field.reject(Message::new(word("validation.color").await))),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::ValidationError;
    use serde_json::{Map, Value, json};

    use super::*;
    use crate::form::{Form, FormComponentSpec, Operation};
    use crate::model_column::fixtures::Post;

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn errors(picker: ColorPicker<Post>, value: Value) -> Vec<String> {
        let form = Form::<Post>::new().components((picker,));
        let input = Map::from_iter([("body".to_owned(), value)]);
        let no_unique = |_| -> Rule { unreachable!("no field is unique") };
        match ready(form.spec.rules(Operation::Edit, no_unique).validate(&input)) {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn a_color_picker_requires_a_hex_color() {
        for valid in [json!("#f59e0b"), json!("#FFF"), json!("#11223344"), Value::Null] {
            assert!(
                errors(ColorPicker::new(Post::BODY), valid.clone()).is_empty(),
                "{valid}"
            );
        }
        for invalid in ["f59e0b", "#f59e0", "red", "rgb(0, 0, 0)"] {
            assert_eq!(
                errors(ColorPicker::new(Post::BODY), json!(invalid)),
                ["The body field must be a valid hexadecimal color."],
                "{invalid}"
            );
        }
    }

    #[test]
    fn a_color_picker_requires_its_own_notation() {
        let cases = [
            (ColorFormat::Rgb, "rgb(14 165 233)", "#0ea5e9"),
            (ColorFormat::Hsl, "hsl(199 89% 48%)", "rgb(14 165 233)"),
            (ColorFormat::Oklch, "oklch(0.6846 0.1479 237.32)", "hsl(199 89% 48%)"),
        ];
        for (format, valid, other) in cases {
            assert!(
                errors(ColorPicker::new(Post::BODY).format(format), json!(valid)).is_empty(),
                "{valid}"
            );
            assert_eq!(
                errors(ColorPicker::new(Post::BODY).format(format), json!(other)),
                ["The body field must be a valid color."],
                "{other}"
            );
        }
        let back = ColorPicker::new(Post::BODY)
            .format(ColorFormat::Rgb)
            .format(ColorFormat::Hex);
        assert_eq!(back.spec.field.rules().len(), 1);
        assert!(errors(back, json!("#0ea5e9")).is_empty());
    }

    #[test]
    fn a_color_picker_gives_the_browser_its_default_and_nullability() {
        let picker = ColorPicker::new(Post::BODY).default("#6366f1");
        assert_eq!(
            serde_json::to_value(picker.spec.to_schema()).unwrap(),
            json!({
                "component": "ColorPicker",
                "name": "body",
                "label": "Body",
                "required": false,
                "default": "#6366f1",
                "nullable": true,
            })
        );
        let title = serde_json::to_value(ColorPicker::new(Post::TITLE).spec.to_schema()).unwrap();
        assert!(title.get("nullable").is_none());
    }

    #[test]
    fn a_color_picker_sends_its_format_alpha_and_swatches() {
        let accent = serde_json::to_value(
            ColorPicker::new(Post::BODY)
                .format(ColorFormat::Oklch)
                .alpha()
                .swatches(["#ef4444", "#f59e0b"])
                .spec
                .to_schema(),
        )
        .unwrap();
        assert_eq!(
            (&accent["format"], &accent["alpha"], &accent["swatches"]),
            (&json!("oklch"), &json!(true), &json!(["#ef4444", "#f59e0b"]))
        );
    }
}
