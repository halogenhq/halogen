use std::marker::PhantomData;

use laravel::validation::Rule;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::select::{OneOfOptions, as_text};
use crate::form::{Field, FormValue, field};
use crate::model_column::ModelColumn;
use crate::schema::{self, SelectOption};

/// A choice of one option among radio buttons, bound to a column of type `V` that a form can write
/// (see [`FormValue`]) and that serializes. Unlike a [`Select`](super::select::Select), it shows
/// every option at once, so it suits a few of them.
///
/// ```ignore
/// Radio::new(Post::visibility).options([("public", "Public"), ("private", "Private")]).inline()
/// Radio::new(Post::priority).options([(1, "Low"), (2, "Normal"), (3, "High")]).default(2)
/// ```
pub struct Radio<M, V> {
    field: Field,
    options: Vec<SelectOption>,
    inline: bool,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V: FormValue> Radio<M, V> {
    /// # Panics
    ///
    /// When the column holds a list, which a radio can't write, so that the panel fails to boot.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: Serialize + DeserializeOwned,
    {
        let name = column.name();
        assert!(
            !V::LIST,
            "the `{name}` radio chooses one value, but its column holds a list: use a multiple select"
        );
        Self {
            field: Field::new(name, V::NULLABLE),
            options: Vec::new(),
            inline: false,
            model: PhantomData,
        }
    }

    /// Sets the options as `(value, label)` pairs, shown in this order, and allows only their values.
    /// A value serializes to a string or a number of the column's type, as in
    /// `[(Visibility::Public, "Public")]` or `[(1, "Low"), (2, "High")]`.
    ///
    /// # Panics
    ///
    /// When the options are already set, or when a value isn't one the column takes or repeats
    /// another, so that the panel fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<String>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        let name = self.field.name();
        assert!(
            self.options.is_empty(),
            "the options of the `{name}` radio are already set"
        );
        for (value, label) in options {
            let value = serde_json::to_value(value)
                .ok()
                .and_then(as_text)
                .unwrap_or_else(|| panic!("an option of the `{name}` radio must serialize to a string or a number"));
            // The browser sends the checked button's value as text, so that is what the column must decode.
            assert!(
                V::decode(Value::String(value.clone())).is_some(),
                "the option `{value}` of the `{name}` radio isn't a value of its column"
            );
            assert!(
                self.options.iter().all(|option| option.value != value),
                "the `{name}` radio has two options with the value `{value}`"
            );
            self.options.push(SelectOption {
                value,
                label: label.into(),
            });
        }
        let rule = OneOfOptions {
            values: self.options.iter().map(|option| option.value.clone()).collect(),
            list: false,
        };
        self.field.rules_mut().add(Rule::custom(rule));
        self
    }

    /// Sets the option the create page starts with checked, which a create also writes when the
    /// input leaves the field out, such as `"public"` or `2`.
    ///
    /// # Panics
    ///
    /// When the value isn't one the column takes, so that the panel fails to boot.
    #[track_caller]
    pub fn default<O: Serialize>(mut self, value: O) -> Self {
        let name = self.field.name();
        let value = serde_json::to_value(value)
            .ok()
            .and_then(as_text)
            .map(Value::String)
            .filter(|value| V::decode(value.clone()).is_some())
            .unwrap_or_else(|| panic!("the default of the `{name}` radio isn't a value of its column"));
        self.field.set_default(value);
        self
    }
}

impl<M, V> Radio<M, V> {
    /// Lays the options out in a row, beside each other, rather than stacked.
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    pub fn is_inline(&self) -> bool {
        self.inline
    }

    fn to_builtin(&self) -> schema::Radio {
        schema::Radio {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            options: self.options.clone(),
            inline: self.inline,
        }
    }
}

field!(Radio<V>);

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::ValidationError;
    use serde::Deserialize;
    use serde_json::{Map, json};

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

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    enum Visibility {
        Public,
        Private,
    }

    impl FormValue for Visibility {
        type Input = Visibility;

        fn decode(value: Value) -> Option<Visibility> {
            serde_json::from_value(value).ok()
        }
    }

    const VISIBILITY: Column<Visibility> = Column("visibility", PhantomData);
    const PRIORITY: Column<Option<i64>> = Column("priority", PhantomData);

    fn visibility() -> Radio<Post, Visibility> {
        Radio::new(VISIBILITY).options([(Visibility::Public, "Public"), (Visibility::Private, "Private")])
    }

    fn priority() -> Radio<Post, Option<i64>> {
        Radio::new(PRIORITY).options([(3, "High"), (2, "Normal"), (1, "Low")])
    }

    fn schema<V: 'static>(radio: Radio<Post, V>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&radio)).unwrap()
    }

    #[test]
    fn options_keep_their_order() {
        let schema = schema(visibility().required());
        assert_eq!(schema["component"], "Radio");
        assert_eq!(schema["required"], true);
        assert_eq!(
            schema["options"],
            json!([{ "value": "public", "label": "Public" }, { "value": "private", "label": "Private" }])
        );
        assert!(schema.get("inline").is_none());
        assert!(schema.get("nullable").is_none());
    }

    #[test]
    fn number_options_are_sent_as_text() {
        assert_eq!(
            schema(priority())["options"],
            json!([
                { "value": "3", "label": "High" },
                { "value": "2", "label": "Normal" },
                { "value": "1", "label": "Low" },
            ])
        );
    }

    #[test]
    fn inline_lays_the_options_out_in_a_row() {
        let radio = visibility().inline();
        assert!(radio.is_inline());
        assert_eq!(schema(radio)["inline"], true);
        assert!(!visibility().is_inline());
    }

    #[test]
    fn a_default_is_a_value_of_the_column() {
        assert_eq!(
            schema(visibility().default(Visibility::Private))["default"],
            json!("private")
        );
        assert_eq!(schema(priority().default(2))["default"], json!("2"));
        assert_eq!(schema(priority())["nullable"], json!(true));
    }

    #[test]
    #[should_panic(expected = "the default of the `visibility` radio isn't a value of its column")]
    fn a_default_outside_the_column_fails_to_boot() {
        let _ = visibility().default("secret");
    }

    #[test]
    #[should_panic(expected = "the option `secret` of the `visibility` radio isn't a value of its column")]
    fn an_option_must_be_a_value_of_the_column() {
        let _ = Radio::<Post, _>::new(VISIBILITY).options([("public", "Public"), ("secret", "Secret")]);
    }

    #[test]
    #[should_panic(expected = "the `priority` radio has two options with the value `1`")]
    fn options_are_unique() {
        let _ = Radio::<Post, _>::new(PRIORITY).options([(1, "Low"), (1, "Again")]);
    }

    #[test]
    #[should_panic(expected = "the options of the `visibility` radio are already set")]
    fn options_are_set_once() {
        let _ = visibility().options([("public", "Public")]);
    }

    #[test]
    #[should_panic(expected = "the `tags` radio chooses one value, but its column holds a list")]
    fn a_list_column_takes_a_multiple_select() {
        let _ = Radio::<Post, _>::new(Post::TAGS);
    }

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn errors<V: 'static>(radio: Radio<Post, V>, value: Value) -> Vec<String> {
        let form = Form::<Post>::new().schema((radio,));
        let mut input = Map::new();
        input.insert(form.fields().next().unwrap().name().into(), value);
        let no_unique = |_| -> Rule { unreachable!("no field is unique") };
        match ready(form.rules(Operation::Edit, no_unique).validate(&input)) {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn only_options_are_valid() {
        assert!(errors(visibility(), json!("private")).is_empty());
        assert_eq!(
            errors(visibility(), json!("secret")),
            ["The selected visibility is invalid."]
        );
        assert_eq!(
            errors(visibility(), json!(["public"])),
            ["The selected visibility is invalid."]
        );
        assert_eq!(
            errors(visibility().required(), json!(null)),
            ["The visibility field is required."]
        );
        assert!(errors(priority(), json!("2")).is_empty());
        assert!(errors(priority(), json!(1)).is_empty());
        assert!(errors(priority(), json!(null)).is_empty());
        assert_eq!(errors(priority(), json!(4)).len(), 1);
    }
}
