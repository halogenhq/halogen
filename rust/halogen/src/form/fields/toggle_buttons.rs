use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::radio::choice;
use super::select::{OptionsFrom, Parents, labelled, options_problem};
use crate::form::{DefaultWith, Field, FormValue, List, Offer, SchemaError, field};
use crate::i18n::{KeyLabels, Label};
use crate::model_column::{Boolean, Marker, ModelColumn};
use crate::options::{EnumColumn, HasColor, HasIcon, enum_options};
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
    spec: ToggleButtonsSpec,
    model: Marker<(M, V, Tip)>,
}

struct ToggleButtonsSpec {
    field: Field,
    options: Vec<SelectOption>,
    option_labels: KeyLabels<String>,
    // Whether `options` or `enum_options` gave the options, which a query may leave empty.
    fixed: bool,
    colors: BTreeMap<String, Color>,
    icons: BTreeMap<String, Icon>,
    boolean: bool,
    multiple: bool,
    grouped: bool,
    columns: Responsive<u8>,
    grid_direction: Option<GridDirection>,
    tooltips: BTreeMap<String, Label>,
    size: Option<ActionSize>,
    hidden_button_labels: bool,
    full_width: bool,
}

impl<M, V, Tip> std::fmt::Debug for ToggleButtons<M, V, Tip> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ToggleButtons")
            .field("boolean", &self.spec.boolean)
            .field("multiple", &self.spec.multiple)
            .field("grouped", &self.spec.grouped)
            .field("hidden_button_labels", &self.spec.hidden_button_labels)
            .field("full_width", &self.spec.full_width)
            .finish_non_exhaustive()
    }
}

impl<M, V: FormValue> ToggleButtons<M, V> {
    /// A group of toggle buttons that writes `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: Serialize + DeserializeOwned,
    {
        let mut field = Field::of(&column, V::NULLABLE);
        field.set_json_schema(V::json_schema);
        if V::LIST {
            field.set_default(Value::Array(Vec::new()));
        } else if !V::NULLABLE {
            field.set_needs_choice();
        }
        let mut spec = ToggleButtonsSpec {
            field,
            options: Vec::new(),
            fixed: false,
            option_labels: KeyLabels::default(),
            colors: BTreeMap::new(),
            icons: BTreeMap::new(),
            boolean: false,
            multiple: V::LIST,
            grouped: false,
            columns: Responsive::default(),
            grid_direction: None,
            tooltips: BTreeMap::new(),
            size: None,
            hidden_button_labels: false,
            full_width: false,
        };
        spec.settle_details();
        Self {
            spec,
            model: PhantomData,
        }
    }

    /// Shows a tooltip on the buttons of some options, as `(value, text)` pairs, such as
    /// `[("wifi", "Wi-Fi for every guest")]`, which
    /// [`hidden_button_labels`](ToggleButtons::hidden_button_labels) needs, before or after the
    /// options. A text reads in the request's locale. The panel
    /// fails to boot when a value isn't one of the options.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to a string, a number or a boolean.
    #[track_caller]
    pub fn tooltips<O: Serialize, D: Into<Label>>(
        self,
        tooltips: impl IntoIterator<Item = (O, D)>,
    ) -> ToggleButtons<M, V, Tipped> {
        let mut tipped = ToggleButtons {
            spec: self.spec,
            model: PhantomData,
        };
        for (value, text) in tooltips {
            let value = tipped.spec.option_value(value, "a tooltip");
            tipped.spec.tooltips.insert(value, text.into());
        }
        tipped.spec.settle_details();
        tipped
    }
}

impl<M, V> ToggleButtons<M, V, Tipped> {
    /// Shows each button's icon alone, which its tooltip explains and its label still names for a
    /// screen reader. The panel fails to boot when an option has no icon or no tooltip.
    ///
    /// # Panics
    ///
    /// When the options come from [`options_with`](ToggleButtons::options_with), which gives none of them an icon.
    #[track_caller]
    pub fn hidden_button_labels(mut self) -> Self {
        assert!(
            self.spec.field.options_from().is_none(),
            "the `{}` toggle buttons load their options without an icon, so their labels can't be hidden",
            self.spec.field.name()
        );
        self.spec.hidden_button_labels = true;
        self.spec.settle_details();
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
    /// Adds options as `(value, label)` pairs after the ones the buttons have, shown in this order,
    /// and allows only their values. A value serializes to a string, a number or a boolean of the
    /// column's type, or of its items' type on a list column, as in `[(Status::Draft, "Draft")]`,
    /// `[(1, "Low"), (2, "High")]` or `[(true, "Open"), (false, "Closed")]`.
    /// A label reads in the request's locale.
    ///
    /// # Panics
    ///
    /// When the buttons are [`boolean`](Self::boolean), or when a value isn't one the column takes,
    /// repeats another or mixes a boolean with other values, so that the panel fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<Label>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        let name = self.spec.field.name();
        assert!(
            !self.spec.is_yes_or_no(),
            "the `{name}` toggle buttons choose Yes or No with `boolean`, which takes no other options"
        );
        assert!(
            self.spec.field.options_from().is_none(),
            "the options of the `{name}` toggle buttons are already set"
        );
        for (value, label) in options {
            let (value, sent) = serde_json::to_value(value).ok().and_then(choice).unwrap_or_else(|| {
                panic!("an option of the `{name}` toggle buttons must serialize to a string, a number or a boolean")
            });
            assert!(
                self.spec.options.is_empty() || self.spec.boolean == sent.is_boolean(),
                "the `{name}` toggle buttons mix boolean options with other values"
            );
            self.spec.boolean = sent.is_boolean();
            // The browser sends what `choice` sends, in a list when it chooses several.
            let sent = if self.spec.multiple {
                Value::Array(vec![sent])
            } else {
                sent
            };
            assert!(
                V::decode(sent).is_some(),
                "the option `{value}` of the `{name}` toggle buttons isn't a value of its column"
            );
            assert!(
                self.spec.options.iter().all(|option| option.value != value),
                "the `{name}` toggle buttons have two options with the value `{value}`"
            );
            let label = self.spec.option_labels.add(value.clone(), label.into());
            self.spec.options.push(SelectOption::new(value, label));
        }
        self.spec.fixed = true;
        self.spec.allow_options();
        self
    }

    /// Adds the options of a column whose type implements [`HasOptions`](crate::HasOptions), such as
    /// an enum: each of its values, labelled by its [`HasLabel`](crate::HasLabel), in their order.
    ///
    /// # Panics
    ///
    /// As [`options`](Self::options) does.
    #[track_caller]
    pub fn enum_options(self) -> Self
    where
        V: EnumColumn,
    {
        self.options(enum_options::<V>())
    }

    /// Chooses between `true` and `false` on a `bool` column, labelled with the panel's messages
    /// `values.true` and `values.false`, "Yes" and "No" in English. For other labels, write
    /// `options([(true, "Open"), (false, "Closed")])`.
    ///
    /// # Panics
    ///
    /// When the buttons have options already, so that the panel fails to boot.
    #[track_caller]
    pub fn boolean(mut self) -> Self
    where
        V: Boolean,
    {
        let name = self.spec.field.name();
        assert!(
            !self.spec.fixed && !self.spec.boolean && self.spec.field.options_from().is_none(),
            "the `{name}` toggle buttons have two sources of options: keep one, such as `options` or `boolean`"
        );
        self.spec.boolean = true;
        self.spec.allow_options();
        self
    }

    /// Gets the options from the value of another field of the form, or of several, as
    /// [`Select::options_with`](super::select::Select::options_with) does:
    ///
    /// ```ignore
    /// ToggleButtons::new(Order::shipping_method)
    ///     .options_with(Order::shipping_country, |country: String| async move { Ok(shipping_methods(&country)) })
    /// ```
    ///
    /// The page loads the options for the parent's value, and again a moment after it changes, which drops a choice
    /// that the new options don't include. A write may only choose among the options of the parents' values, and an
    /// edit may keep the choice and the parents that the record holds.
    ///
    /// # Panics
    ///
    /// When the options are already set, some are disabled or their labels are hidden, or when a parent is the field's
    /// own column, so that the panel fails to boot.
    #[track_caller]
    pub fn options_with<P, K, F, Fut, I, O, L>(mut self, parents: P, options: F) -> Self
    where
        P: Parents<M, K>,
        F: Fn(P::Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<I>> + Send + 'static,
        I: IntoIterator<Item = (O, L)>,
        O: Serialize,
        L: Into<String>,
    {
        let name = self.spec.field.name();
        assert!(
            !self.spec.fixed && !self.spec.boolean && self.spec.field.options_from().is_none(),
            "the options of the `{name}` toggle buttons are already set"
        );
        assert!(
            !self.spec.field.disables_options(),
            "the `{name}` toggle buttons disable options, which `options_with` loads for each request"
        );
        assert!(
            !self.spec.hidden_button_labels,
            "the `{name}` toggle buttons hide their labels, and `options_with` gives no icon to show instead"
        );
        let options = OptionsFrom::new(name, "toggle buttons", parents, options);
        self.spec.field.set_options_from(options);
        self.spec.settle_details();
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
        let name = self.spec.field.name();
        let value = option_value::<V>(value, self.spec.multiple)
            .unwrap_or_else(|| panic!("the default of the `{name}` toggle buttons isn't a value of its column"));
        self.spec.field.set_default(value);
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(async |user: &User| Ok(user.visibility))`. A create also writes it when
    /// the input leaves the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens. An error of
    /// `default` answers the page.
    pub fn default_with<U, O>(
        mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = O> + Send + Sync + 'static,
    ) -> Self
    where
        U: Send + Sync + 'static,
        O: Serialize,
    {
        let multiple = self.spec.multiple;
        self.spec
            .field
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
    /// `[("published", Color::Success)]`, before or after the options. The others are
    /// `Color::Primary`. The panel fails to boot when a value isn't one of the options.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to a string, a number or a boolean.
    #[track_caller]
    pub fn colors<O: Serialize>(mut self, colors: impl IntoIterator<Item = (O, Color)>) -> Self {
        for (value, color) in colors {
            let value = self.spec.option_value(value, "a color");
            self.spec.colors.insert(value, color);
        }
        self.spec.settle_details();
        self
    }

    /// Colors each option's button by its enum's [`HasColor`](crate::HasColor), as [`colors`](Self::colors) does
    /// with `Status::colors()`.
    ///
    /// # Panics
    ///
    /// As [`colors`](Self::colors) does.
    #[track_caller]
    pub fn enum_colors(self) -> Self
    where
        V: EnumColumn<Enum: HasColor>,
    {
        self.colors(V::Enum::colors())
    }

    /// Shows an icon on the buttons of some options, as `(value, icon)` pairs, such as
    /// `[("draft", Icon::Pencil)]`, before or after the options. The panel fails to boot when a value
    /// isn't one of the options.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to a string, a number or a boolean.
    #[track_caller]
    pub fn icons<O: Serialize>(mut self, icons: impl IntoIterator<Item = (O, Icon)>) -> Self {
        for (value, icon) in icons {
            let value = self.spec.option_value(value, "an icon");
            self.spec.icons.insert(value, icon);
        }
        self.spec.settle_details();
        self
    }

    /// Shows the icon that each option's enum gives it with [`HasIcon`](crate::HasIcon), as [`icons`](Self::icons)
    /// does with `Status::icons()`.
    ///
    /// # Panics
    ///
    /// As [`icons`](Self::icons) does.
    #[track_caller]
    pub fn enum_icons(self) -> Self
    where
        V: EnumColumn<Enum: HasIcon>,
    {
        self.icons(V::Enum::icons())
    }

    /// Joins the buttons into one control, rather than spacing them apart.
    pub fn grouped(mut self) -> Self {
        self.spec.grouped = true;
        self
    }

    /// Lays the buttons out in `columns` columns, as `columns(3)`, of which the container shows as
    /// many as keep 14rem each, or `Responsive::new(1).from(ContainerSize::Md, 4)`, rather than in a row that wraps.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.columns = columns.into().into_responsive();
        self
    }

    /// Fills the columns in `direction`: across, row by row, by default, or down with
    /// `GridDirection::Column`.
    pub fn grid_direction(mut self, direction: GridDirection) -> Self {
        self.spec.grid_direction = Some(direction);
        self
    }

    /// Shows the buttons of the options that `disabled` holds for, given each option's value as text and
    /// the request's [`Offer`], its user and locale, but keeps the user from pressing them, which the
    /// server refuses too. The panel asks it on each request.
    ///
    /// # Panics
    ///
    /// When the options come from [`options_with`](Self::options_with), so that the panel fails to boot.
    #[track_caller]
    pub fn disabled_options_with(
        mut self,
        disabled: impl Fn(&str, &Offer<'_>) -> bool + Send + Sync + 'static,
    ) -> Self {
        assert!(
            self.spec.field.options_from().is_none(),
            "the `{}` toggle buttons load their options, which they can't disable",
            self.spec.field.name()
        );
        let values = self.spec.values();
        self.spec.field.set_disabled_options(values, Arc::new(disabled));
        self
    }

    /// Sizes the buttons, `ActionSize::Medium` by default, as a form's other controls are.
    pub fn size(mut self, size: ActionSize) -> Self {
        self.spec.size = Some(size);
        self
    }

    /// Stretches the buttons to fill the field's width.
    pub fn full_width(mut self) -> Self {
        self.spec.full_width = true;
        self
    }
}

impl ToggleButtonsSpec {
    // A disabled option stays among those that the rule allows: the request's `disabled_options_with` refuses it.
    fn allow_options(&mut self) {
        let allowed = labelled(self.values(), &self.options, &self.option_labels);
        self.field.rules_mut().one_of_options(allowed, self.multiple);
        self.field.set_disabled_values(self.values());
        self.settle_details();
    }

    #[track_caller]
    fn option_value<O: Serialize>(&self, value: O, what: &str) -> String {
        let name = self.field.name();
        serde_json::to_value(value)
            .ok()
            .and_then(choice)
            .map(|(value, _)| value)
            .unwrap_or_else(|| {
                panic!(
                    "{what} of the `{name}` toggle buttons is for a value that isn't a string, a number or a boolean"
                )
            })
    }

    fn settle_details(&mut self) {
        let values = self.values();
        let details = [
            ("a color", self.colors.keys().collect()),
            ("an icon", self.icons.keys().collect()),
            ("a tooltip", self.tooltips.keys().collect()),
        ];
        let given = self.fixed || self.boolean || self.field.options_from().is_some();
        let problem = options_problem(
            &self.field,
            given,
            "`options`, `enum_options`, `boolean` or `options_with`",
            &values,
            details,
        )
        .or_else(|| {
            let bare = values
                .iter()
                .find(|value| !self.icons.contains_key(*value) || !self.tooltips.contains_key(*value))?;
            self.hidden_button_labels.then(|| SchemaError::HiddenButtonLabel {
                field: [self.field.name()],
                value: bare.clone(),
            })
        });
        self.field.set_option_problem(problem);
    }

    // Whether `boolean` gave the buttons their two choices, rather than options of booleans.
    fn is_yes_or_no(&self) -> bool {
        self.boolean && !self.fixed
    }

    fn values(&self) -> Vec<String> {
        if self.is_yes_or_no() {
            return vec![true.to_string(), false.to_string()];
        }
        self.options.iter().map(|option| option.value.clone()).collect()
    }

    fn to_builtin(&self) -> schema::ToggleButtons {
        let mut options = self.options.clone();
        self.option_labels.relabel_options(&mut options);
        schema::ToggleButtons {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            options,
            options_from: self.field.options_from().map(OptionsFrom::to_schema),
            colors: self.colors.clone(),
            icons: self.icons.clone(),
            boolean: self.boolean,
            multiple: self.multiple,
            grouped: self.grouped,
            columns: self.columns,
            grid_direction: self.grid_direction,
            // The request's `FieldAccess` gives those of `disabled_options_with`.
            disabled_options: Vec::new(),
            tooltips: self
                .tooltips
                .iter()
                .map(|(value, text)| (value.clone(), text.text()))
                .collect(),
            size: self.size,
            hidden_button_labels: self.hidden_button_labels,
            full_width: self.full_width,
        }
    }
}

field!(ToggleButtons<V, Tip>, ToggleButtonsSpec);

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
    use laravel::db::Json;
    use laravel::validation::{Rule, ValidationError};
    use serde_json::{Map, json};

    use super::*;
    use crate::form::fields::readers::{EDITOR, Reader, WRITER, save, seen};
    use crate::form::{Form, FormComponentSpec, Operation, SchemaError};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;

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
        serde_json::to_value(buttons.spec.to_schema()).unwrap()
    }

    fn errors<V: 'static>(buttons: ToggleButtons<Post, V>, value: Value) -> Vec<String> {
        let form = Form::<Post>::new().components((buttons,));
        let name = form.fields().next().unwrap().name();
        let input = Map::from_iter([(name.to_owned(), value)]);
        let no_unique = |_| -> Rule { unreachable!("no field is unique") };
        match ready(form.spec.rules(Operation::Edit, no_unique).validate(&input)) {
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
    fn a_color_is_for_an_option() {
        let form = Form::<Post>::new().components((status().colors([("secret", Color::Danger)]),));
        assert_eq!(
            form.spec.check(&[]),
            Err(SchemaError::UnmatchedOption {
                field: ["title"],
                detail: "a color",
                value: "secret".into(),
            })
        );
    }

    #[test]
    #[should_panic(expected = "the option `rust` of the `published` toggle buttons isn't a value of its column")]
    fn an_option_must_be_a_value_of_the_column() {
        let _ = ToggleButtons::<Post, _>::new(Post::PUBLISHED).options([("rust", "Rust")]);
    }

    #[test]
    fn options_add_up() {
        let buttons = ToggleButtons::<Post, _>::new(Post::TITLE)
            .options([("draft", "Draft")])
            .options([("live", "Live")]);
        assert_eq!(
            schema(buttons)["options"],
            json!([{ "value": "draft", "label": "Draft" }, { "value": "live", "label": "Live" }])
        );
    }

    #[test]
    #[should_panic(
        expected = "the `published` toggle buttons choose Yes or No with `boolean`, which takes no other options"
    )]
    fn boolean_buttons_have_their_options() {
        let _ = ToggleButtons::new(Post::PUBLISHED).boolean().options([(true, "Open")]);
    }

    #[test]
    fn buttons_without_options_fail_the_boot() {
        let form = Form::<Post>::new().components((ToggleButtons::<Post, _>::new(Post::TITLE),));
        assert_eq!(
            form.spec.check(&[]),
            Err(SchemaError::NoOptions {
                field: ["title"],
                sources: "`options`, `enum_options`, `boolean` or `options_with`",
            })
        );
    }

    #[test]
    #[should_panic(expected = "the default of the `tags` toggle buttons isn't a value of its column")]
    fn a_list_default_is_a_list() {
        let _ = tags().default("rust");
    }

    #[test]
    fn a_disabled_option_shows_but_is_refused() {
        let form = Form::<Post>::new().components((tags().disabled_options_with(|value, offer| {
            value == "php" && offer.user::<Reader>().is_some_and(|reader| !reader.editor)
        }),));
        assert_eq!(seen(&form, &WRITER)["disabledOptions"], json!(["php"]));
        assert_eq!(save(&form, &WRITER, None, json!(["rust"])), Ok(()));
        assert!(save(&form, &WRITER, None, json!(["php"])).is_err());
        let record = Map::from_iter([("tags".to_owned(), json!(["php"]))]);
        assert_eq!(save(&form, &WRITER, Some(&record), json!(["php", "rust"])), Ok(()));
        assert!(seen(&form, &EDITOR).get("disabledOptions").is_none());
        assert_eq!(save(&form, &EDITOR, None, json!(["php"])), Ok(()));
    }

    #[test]
    fn buttons_are_laid_out_sized_and_explained() {
        let status = serde_json::to_value(
            status()
                .icons([("published", Icon::Check)])
                .tooltips([("draft", "Not live yet"), ("published", "On the website")])
                .hidden_button_labels()
                .columns(2)
                .grid_direction(GridDirection::Column)
                .size(ActionSize::Small)
                .full_width()
                .spec
                .to_schema(),
        )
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
    fn hidden_labels_need_an_icon_and_a_tooltip() {
        let check =
            |buttons: ToggleButtons<Post, String, Tipped>| Form::<Post>::new().components((buttons,)).spec.check(&[]);
        assert_eq!(
            check(status().tooltips([("draft", "Not live yet")]).hidden_button_labels()),
            Err(SchemaError::HiddenButtonLabel {
                field: ["title"],
                value: "published".into(),
            })
        );
        let labelled = ToggleButtons::<Post, String>::new(Post::TITLE)
            .tooltips([("draft", "Not live yet"), ("published", "Live")])
            .hidden_button_labels()
            .icons([("draft", Icon::Pencil), ("published", Icon::Globe)])
            .options([("draft", "Draft"), ("published", "Published")]);
        assert_eq!(check(labelled), Ok(()));
    }

    #[test]
    fn options_follow_another_field() {
        let buttons = ToggleButtons::new(Post::TAGS)
            .multiple()
            .options_with(Post::TITLE, |_: String| async { Ok([("rust", "Rust")]) });
        let schema = schema(buttons);
        assert_eq!(schema["optionsFrom"], "title");
        assert!(schema.get("options").is_none());
    }

    #[test]
    #[should_panic(expected = "the options of the `title` toggle buttons are already set")]
    fn options_have_one_source() {
        let _ = status().options_with(Post::BODY, |_: String| async { Ok([("draft", "Draft")]) });
    }
}
