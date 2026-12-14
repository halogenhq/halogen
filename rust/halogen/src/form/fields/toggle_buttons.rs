use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::radio::choice;
use super::select::labelled;
use crate::form::{Field, FormValue, List, field};
use crate::model_column::{Boolean, ModelColumn};
use crate::schema::{self, ActionSize, Color, GridDirection, Icon, Responsive, SelectOption};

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
pub struct ToggleButtons<M, V, Tip = Untipped> {
    field: Field,
    options: Vec<SelectOption>,
    colors: BTreeMap<String, Color>,
    icons: BTreeMap<String, Icon>,
    boolean: bool,
    multiple: bool,
    grouped: bool,
    columns: Responsive<u8>,
    grid_direction: Option<GridDirection>,
    disabled: Option<Arc<DisabledFn>>,
    tooltips: BTreeMap<String, String>,
    size: Option<ActionSize>,
    hidden_button_labels: bool,
    full_width: bool,
    model: PhantomData<fn() -> (M, V)>,
    tip: PhantomData<fn() -> Tip>,
}

impl<M, V, Tip> std::fmt::Debug for ToggleButtons<M, V, Tip> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ToggleButtons")
            .field("boolean", &self.boolean)
            .field("multiple", &self.multiple)
            .field("grouped", &self.grouped)
            .field("hidden_button_labels", &self.hidden_button_labels)
            .field("full_width", &self.full_width)
            .finish_non_exhaustive()
    }
}

impl<M, V: FormValue> ToggleButtons<M, V> {
    /// A group of toggle buttons that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: Serialize + DeserializeOwned,
    {
        let mut field = Field::of(&column, V::NULLABLE);
        field.set_json_schema(V::json_schema);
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
            columns: Responsive::default(),
            grid_direction: None,
            disabled: None,
            tooltips: BTreeMap::new(),
            size: None,
            hidden_button_labels: false,
            full_width: false,
            model: PhantomData,
            tip: PhantomData,
        }
    }

    /// Shows a tooltip on the buttons of some options, as `(value, text)` pairs, such as
    /// `[("wifi", "Wi-Fi for every guest")]`, which
    /// [`hidden_button_labels`](ToggleButtons::hidden_button_labels) needs.
    ///
    /// # Panics
    ///
    /// When a value isn't one of the options, which are set first, so that the panel fails to boot.
    #[track_caller]
    pub fn tooltips<O: Serialize, D: Into<String>>(
        self,
        tooltips: impl IntoIterator<Item = (O, D)>,
    ) -> ToggleButtons<M, V, Tipped> {
        let mut tipped = ToggleButtons {
            field: self.field,
            options: self.options,
            colors: self.colors,
            icons: self.icons,
            boolean: self.boolean,
            multiple: self.multiple,
            grouped: self.grouped,
            columns: self.columns,
            grid_direction: self.grid_direction,
            disabled: self.disabled,
            tooltips: self.tooltips,
            size: self.size,
            hidden_button_labels: self.hidden_button_labels,
            full_width: self.full_width,
            model: PhantomData,
            tip: PhantomData,
        };
        for (value, text) in tooltips {
            let value = tipped.option_value(value, "tooltip");
            tipped.tooltips.insert(value, text.into());
        }
        tipped
    }
}

impl<M, V> ToggleButtons<M, V, Tipped> {
    /// Shows each button's icon alone, which its tooltip explains and its label still names for a
    /// screen reader. Every option needs an icon and a tooltip, which are set first.
    ///
    /// # Panics
    ///
    /// When an option has no icon or no tooltip, so that the panel fails to boot.
    #[track_caller]
    pub fn hidden_button_labels(mut self) -> Self {
        let name = self.field.name();
        for value in self.values() {
            assert!(
                self.icons.contains_key(&value) && self.tooltips.contains_key(&value),
                "the option `{value}` of the `{name}` toggle buttons hides its label, so it needs an icon and a tooltip"
            );
        }
        self.hidden_button_labels = true;
        self
    }
}

/// [`ToggleButtons`] whose buttons have no tooltips, so their labels show.
#[derive(Debug)]
pub enum Untipped {}

/// [`ToggleButtons`] whose buttons have tooltips, which
/// [`hidden_button_labels`](ToggleButtons::hidden_button_labels) needs.
#[derive(Debug)]
pub enum Tipped {}

impl<M, V: FormValue, Tip> ToggleButtons<M, V, Tip> {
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
            self.options.push(SelectOption::new(value, label));
        }
        self.allow_options();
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
        self.allow_options();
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

impl<M, V, Tip> ToggleButtons<M, V, Tip> {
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

    /// Lays the buttons out in `columns` columns, as `columns(3)`, of which the container shows as
    /// many as keep 14rem each, or `Responsive::new(1).from(ContainerSize::Md, 4)`, rather than in a row that wraps.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.columns = columns.into().into_responsive();
        self
    }

    /// Fills the columns in `direction`: across, row by row, by default, or down with
    /// `GridDirection::Column`.
    pub fn grid_direction(mut self, direction: GridDirection) -> Self {
        self.grid_direction = Some(direction);
        self
    }

    /// Shows the buttons of the options whose value `disabled` holds for, given as text, but lets no
    /// one press them, which the server refuses too.
    pub fn disabled_options_with(mut self, disabled: impl Fn(&str) -> bool + Send + Sync + 'static) -> Self {
        self.disabled = Some(Arc::new(disabled));
        self.allow_options();
        self
    }

    /// Sizes the buttons, `ActionSize::Medium` by default, as a form's other controls are.
    pub fn size(mut self, size: ActionSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Stretches the buttons to fill the field's width.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// The values that `disabled_options_with` disables.
    fn disabled_values(&self) -> Vec<String> {
        match &self.disabled {
            Some(disabled) => self.values().into_iter().filter(|value| disabled(value)).collect(),
            None => Vec::new(),
        }
    }

    /// Allows only the options that may be chosen: those set, or `true` and `false`, but the
    /// disabled ones.
    fn allow_options(&mut self) {
        let disabled = self.disabled_values();
        let values = self.values().into_iter().filter(|value| !disabled.contains(value));
        let allowed = labelled(values, &self.options);
        self.field.rules_mut().one_of_options(allowed, self.multiple);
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
            columns: self.columns,
            grid_direction: self.grid_direction,
            disabled_options: self.disabled_values(),
            tooltips: self.tooltips.clone(),
            size: self.size,
            hidden_button_labels: self.hidden_button_labels,
            full_width: self.full_width,
        }
    }
}

field!(ToggleButtons<V, Tip>);

type DisabledFn = dyn Fn(&str) -> bool + Send + Sync;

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

    use laravel::db::Json;
    use laravel::validation::{Rule, ValidationError};
    use serde_json::{Map, json};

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

    #[test]
    fn a_disabled_option_shows_but_is_refused() {
        let disabled = || tags().disabled_options_with(|value| value == "php");
        assert_eq!(schema(disabled())["disabledOptions"], json!(["php"]));
        assert!(errors(disabled(), json!(["rust"])).is_empty());
        assert_eq!(errors(disabled(), json!(["php"])).len(), 1);
    }

    #[test]
    fn buttons_are_laid_out_sized_and_explained() {
        let status = serde_json::to_value(FormComponent::<Post>::to_schema(
            &status()
                .icons([("published", Icon::Check)])
                .tooltips([("draft", "Not live yet"), ("published", "On the website")])
                .hidden_button_labels()
                .columns(2)
                .grid_direction(GridDirection::Column)
                .size(ActionSize::Small)
                .full_width(),
        ))
        .unwrap();
        assert_eq!(
            (&status["tooltips"], &status["hiddenButtonLabels"]),
            (
                &json!({ "draft": "Not live yet", "published": "On the website" }),
                &json!(true)
            )
        );
        assert_eq!(
            (
                &status["columns"],
                &status["gridDirection"],
                &status["size"],
                &status["fullWidth"]
            ),
            (
                &json!({ "default": 1, "md": 2 }),
                &json!("column"),
                &json!("sm"),
                &json!(true)
            )
        );
    }

    #[test]
    #[should_panic(
        expected = "the option `published` of the `title` toggle buttons hides its label, so it needs an icon and a tooltip"
    )]
    fn hidden_labels_need_an_icon_and_a_tooltip() {
        let _ = status().tooltips([("draft", "Not live yet")]).hidden_button_labels();
    }
}
