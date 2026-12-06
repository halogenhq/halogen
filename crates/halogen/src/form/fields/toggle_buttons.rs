use std::collections::BTreeMap;
use std::marker::PhantomData;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::radio::choice;
use crate::form::{Field, FormValue, List, field};
use crate::model_column::{Boolean, ModelColumn};
use crate::schema::{self, Color, Icon, SelectOption};

/// A choice among options shown as buttons, each with its own color and icon, bound to a column of
/// type `V` that a form can write (see [`FormValue`]) and that serializes. On a list column, such as
/// `Json<Vec<String>>`, it chooses several.
///
/// ```ignore
/// ToggleButtons::new(Post::status)
///     .options([("draft", "Draft"), ("published", "Published")])
///     .colors([("draft", Color::Warning), ("published", Color::Success)])
///     .icons([("draft", Icon::Pencil), ("published", Icon::Check)])
///     .default("draft")
/// ToggleButtons::new(Post::tags).options([("rust", "Rust"), ("php", "PHP")]).multiple().grouped()
/// ToggleButtons::new(Post::comments_enabled).boolean()
/// ```
pub struct ToggleButtons<M, V> {
    field: Field,
    options: Vec<SelectOption>,
    colors: BTreeMap<String, Color>,
    icons: BTreeMap<String, Icon>,
    boolean: bool,
    multiple: bool,
    grouped: bool,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V: FormValue> ToggleButtons<M, V> {
    /// A group of toggle buttons that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: Serialize + DeserializeOwned,
    {
        let mut field = Field::of(&column, V::NULLABLE);
        if V::LIST {
            field.set_default(Value::Array(Vec::new()));
        }
        Self {
            field,
            options: Vec::new(),
            colors: BTreeMap::new(),
            icons: BTreeMap::new(),
            boolean: false,
            multiple: V::LIST,
            grouped: false,
            model: PhantomData,
        }
    }

    /// Sets the options as `(value, label)` pairs, shown in this order, and allows only their values.
    /// A value serializes to a string, a number or a boolean of the column's type, or of its items'
    /// type on a list column, as in `[(Status::Draft, "Draft")]`, `[(1, "Low"), (2, "High")]` or
    /// `[(true, "Open"), (false, "Closed")]`.
    ///
    /// # Panics
    ///
    /// When the options are already set, or when a value isn't one the column takes, repeats another
    /// or mixes a boolean with other values, so that the panel fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<String>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        let name = self.field.name();
        assert!(
            self.options.is_empty() && !self.boolean,
            "the options of the `{name}` toggle buttons are already set"
        );
        for (value, label) in options {
            let (value, sent) = serde_json::to_value(value).ok().and_then(choice).unwrap_or_else(|| {
                panic!("an option of the `{name}` toggle buttons must serialize to a string, a number or a boolean")
            });
            assert!(
                self.options.is_empty() || self.boolean == sent.is_boolean(),
                "the `{name}` toggle buttons mix boolean options with other values"
            );
            self.boolean = sent.is_boolean();
            // The browser sends what `choice` sends, in a list when it chooses several.
            let sent = if self.multiple { Value::Array(vec![sent]) } else { sent };
            assert!(
                V::decode(sent).is_some(),
                "the option `{value}` of the `{name}` toggle buttons isn't a value of its column"
            );
            assert!(
                self.options.iter().all(|option| option.value != value),
                "the `{name}` toggle buttons have two options with the value `{value}`"
            );
            self.options.push(SelectOption {
                value,
                label: label.into(),
            });
        }
        let values = self.values();
        self.field.rules_mut().one_of_options(values, self.multiple);
        self
    }

    /// Chooses between `true` and `false` on a `bool` column, labelled with the panel's messages
    /// `values.true` and `values.false`, "Yes" and "No" in English. For other labels, write
    /// `options([(true, "Open"), (false, "Closed")])`.
    ///
    /// # Panics
    ///
    /// When the options are already set, so that the panel fails to boot.
    #[track_caller]
    pub fn boolean(mut self) -> Self
    where
        V: Boolean,
    {
        let name = self.field.name();
        assert!(
            self.options.is_empty() && !self.boolean,
            "the options of the `{name}` toggle buttons are already set"
        );
        self.boolean = true;
        let values = self.values();
        self.field.rules_mut().one_of_options(values, false);
        self
    }

    /// Sets the option the create page starts with chosen, which a create also writes when the input
    /// leaves the field out, such as `"draft"`, `2` or `true`; on a list column, the options, such
    /// as `["rust"]`.
    ///
    /// # Panics
    ///
    /// When the value isn't one the column takes, so that the panel fails to boot.
    #[track_caller]
    pub fn default<O: Serialize>(mut self, value: O) -> Self {
        let name = self.field.name();
        let value = option_value::<V>(value, self.multiple)
            .unwrap_or_else(|| panic!("the default of the `{name}` toggle buttons isn't a value of its column"));
        self.field.set_default(value);
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(|user: &User| user.visibility)`. A create also writes it when the input leaves
    /// the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens.
    pub fn default_with<U, O>(mut self, default: impl Fn(&U) -> O + Send + Sync + 'static) -> Self
    where
        U: Send + Sync + 'static,
        O: Serialize,
    {
        let multiple = self.multiple;
        self.field
            .set_default_with(default, move |value| option_value::<V>(value, multiple));
        self
    }

    /// Lets the user choose several options. The column must be a list, such as `Json<Vec<String>>`,
    /// which toggle buttons on such a column always write, so this states it where the form is read.
    pub fn multiple(self) -> Self
    where
        V: List,
    {
        self
    }
}

impl<M, V> ToggleButtons<M, V> {
    /// Colors the buttons of some options while they are chosen, as `(value, color)` pairs, such as
    /// `[("published", Color::Success)]`. The others are `Color::Primary`.
    ///
    /// # Panics
    ///
    /// When a value isn't one of the options, which are set first, so that the panel fails to boot.
    #[track_caller]
    pub fn colors<O: Serialize>(mut self, colors: impl IntoIterator<Item = (O, Color)>) -> Self {
        for (value, color) in colors {
            let value = self.option_value(value, "color");
            self.colors.insert(value, color);
        }
        self
    }

    /// Shows an icon on the buttons of some options, as `(value, icon)` pairs, such as
    /// `[("draft", Icon::Pencil)]`.
    ///
    /// # Panics
    ///
    /// When a value isn't one of the options, which are set first, so that the panel fails to boot.
    #[track_caller]
    pub fn icons<O: Serialize>(mut self, icons: impl IntoIterator<Item = (O, Icon)>) -> Self {
        for (value, icon) in icons {
            let value = self.option_value(value, "icon");
            self.icons.insert(value, icon);
        }
        self
    }

    /// Joins the buttons into one control, rather than spacing them apart.
    pub fn grouped(mut self) -> Self {
        self.grouped = true;
        self
    }

    /// The value of the option `value`, which a `what`, such as a color, is for.
    #[track_caller]
    fn option_value<O: Serialize>(&self, value: O, what: &str) -> String {
        let name = self.field.name();
        serde_json::to_value(value)
            .ok()
            .and_then(choice)
            .map(|(value, _)| value)
            .filter(|value| self.values().contains(value))
            .unwrap_or_else(|| panic!("a {what} of the `{name}` toggle buttons isn't for one of its options"))
    }

    /// The options' values, which `boolean` toggle buttons without options have as `true` and `false`.
    fn values(&self) -> Vec<String> {
        if self.boolean && self.options.is_empty() {
            return vec![true.to_string(), false.to_string()];
        }
        self.options.iter().map(|option| option.value.clone()).collect()
    }

    fn to_builtin(&self) -> schema::ToggleButtons {
        schema::ToggleButtons {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            options: self.options.clone(),
            colors: self.colors.clone(),
            icons: self.icons.clone(),
            boolean: self.boolean,
            multiple: self.multiple,
            grouped: self.grouped,
        }
    }
}

field!(ToggleButtons<V>);

/// `value` as the JSON that toggle buttons send for it, a list of them when `multiple`, or `None`
/// when it isn't a value of the column `V`.
fn option_value<V: FormValue>(value: impl Serialize, multiple: bool) -> Option<Value> {
    let sent = |value| choice(value).map(|(_, sent)| sent);
    match serde_json::to_value(value) {
        Ok(Value::Array(items)) if multiple => items.into_iter().map(sent).collect::<Option<_>>().map(Value::Array),
        Ok(value) if !multiple => sent(value),
        _ => None,
    }
    .filter(|value| V::decode(value.clone()).is_some())
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::{Rule, ValidationError};
    use serde_json::{Map, json};
    use sqlx::types::Json;

    use super::*;
    use crate::form::{Form, FormComponent, Operation};
    use crate::model_column::fixtures::Post;

    fn status() -> ToggleButtons<Post, String> {
        ToggleButtons::new(Post::TITLE)
            .options([("draft", "Draft"), ("published", "Published")])
            .colors([("published", Color::Success)])
            .icons([("draft", Icon::Pencil)])
    }

    fn tags() -> ToggleButtons<Post, Json<Vec<String>>> {
        ToggleButtons::new(Post::TAGS)
            .options([("rust", "Rust"), ("php", "PHP")])
            .multiple()
    }

    fn schema<V: 'static>(buttons: ToggleButtons<Post, V>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&buttons)).unwrap()
    }

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn errors<V: 'static>(buttons: ToggleButtons<Post, V>, value: Value) -> Vec<String> {
        let form = Form::<Post>::new().components((buttons,));
        let name = form.fields().next().unwrap().name();
        let input = Map::from_iter([(name.to_owned(), value)]);
        let no_unique = |_| -> Rule { unreachable!("no field is unique") };
        match ready(form.rules(Operation::Edit, no_unique).validate(&input)) {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn options_carry_their_colors_and_icons() {
        let schema = schema(status().grouped().default("draft"));
        assert_eq!(schema["component"], "ToggleButtons");
        assert_eq!(
            schema["options"],
            json!([{ "value": "draft", "label": "Draft" }, { "value": "published", "label": "Published" }])
        );
        assert_eq!(schema["colors"], json!({ "published": "success" }));
        assert_eq!(schema["icons"], json!({ "draft": "pencil" }));
        assert_eq!(schema["grouped"], json!(true));
        assert_eq!(schema["default"], json!("draft"));
        for absent in ["nullable", "boolean", "multiple"] {
            assert!(schema.get(absent).is_none(), "{absent}");
        }
    }

    #[test]
    fn a_list_column_chooses_several() {
        let chosen = schema(tags().default(["rust"]));
        assert_eq!(chosen["multiple"], json!(true));
        assert_eq!(chosen["default"], json!(["rust"]));
        assert_eq!(schema(tags())["default"], json!([]));
        assert!(errors(tags(), json!(["rust", "php"])).is_empty());
        assert!(errors(tags(), json!([])).is_empty());
        assert_eq!(errors(tags(), json!(["go"])), ["The selected tags is invalid."]);
        assert_eq!(errors(tags(), json!("rust")), ["The selected tags is invalid."]);
    }

    #[test]
    fn only_options_are_valid() {
        assert!(errors(status(), json!("published")).is_empty());
        assert_eq!(errors(status(), json!("secret")), ["The selected title is invalid."]);
        let published = || ToggleButtons::new(Post::PUBLISHED).boolean();
        assert_eq!(schema(published())["boolean"], json!(true));
        assert!(errors(published(), json!(false)).is_empty());
        assert_eq!(
            errors(published(), json!("maybe")),
            ["The selected published is invalid."]
        );
    }

    #[test]
    #[should_panic(expected = "a color of the `title` toggle buttons isn't for one of its options")]
    fn a_color_is_for_an_option() {
        let _ = status().colors([("secret", Color::Danger)]);
    }

    #[test]
    #[should_panic(expected = "the option `rust` of the `published` toggle buttons isn't a value of its column")]
    fn an_option_must_be_a_value_of_the_column() {
        let _ = ToggleButtons::<Post, _>::new(Post::PUBLISHED).options([("rust", "Rust")]);
    }

    #[test]
    #[should_panic(expected = "the default of the `tags` toggle buttons isn't a value of its column")]
    fn a_list_default_is_a_list() {
        let _ = tags().default("rust");
    }
}
