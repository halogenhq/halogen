use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::select::{OptionsFrom, Parents, as_text, labelled, options_problem};
use crate::form::{DefaultWith, Field, FormValue, Offer, field};
use crate::i18n::{KeyLabels, Label};
use crate::model_column::{Boolean, ModelColumn};
use crate::options::{EnumColumn, HasIcon, enum_options};
use crate::schema::{self, GridDirection, Icon, Responsive, SelectOption};

/// A choice of one option among radio buttons, bound to a column of type `V` that a form can write
/// (see [`FormValue`]) and that serializes. Unlike a [`Select`](super::select::Select), it shows
/// every option at once, so it suits a few of them.
///
/// ```ignore
/// Radio::new(Post::visibility)
///     .options([("public", "Public"), ("private", "Private")])
///     .descriptions([("private", "Only you can see it.")])
///     .inline()
/// Radio::new(Post::priority).options([(1, "Low"), (2, "Normal"), (3, "High")]).default(2)
/// Radio::new(Post::comments_enabled).boolean().default(true)
/// ```
pub struct Radio<M, V> {
    spec: RadioSpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct RadioSpec {
    field: Field,
    options: Vec<SelectOption>,
    option_labels: KeyLabels<String>,
    // Whether `options` or `enum_options` gave the options, which a query may leave empty.
    fixed: bool,
    descriptions: BTreeMap<String, Label>,
    cards: bool,
    icons: BTreeMap<String, Icon>,
    boolean: bool,
    inline: bool,
    columns: Responsive<u8>,
    grid_direction: Option<GridDirection>,
}

impl<M, V> std::fmt::Debug for Radio<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Radio")
            .field("boolean", &self.spec.boolean)
            .field("inline", &self.spec.inline)
            .field("cards", &self.spec.cards)
            .finish_non_exhaustive()
    }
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
        let mut field = Field::of(&column, V::NULLABLE);
        field.set_json_schema(V::json_schema);
        if !V::NULLABLE {
            field.set_needs_choice();
        }
        let mut spec = RadioSpec {
            field,
            options: Vec::new(),
            fixed: false,
            option_labels: KeyLabels::default(),
            descriptions: BTreeMap::new(),
            cards: false,
            icons: BTreeMap::new(),
            boolean: false,
            inline: false,
            columns: Responsive::default(),
            grid_direction: None,
        };
        spec.settle_details();
        Self {
            spec,
            model: PhantomData,
        }
    }

    /// Adds options as `(value, label)` pairs after the ones the radio has, shown in this order, and
    /// allows only their values. A value serializes to a string, a number or a boolean of the
    /// column's type, as in `[(Visibility::Public, "Public")]`, `[(1, "Low"), (2, "High")]` or
    /// `[(true, "Open"), (false, "Closed")]`.
    /// A label reads in the request's locale.
    ///
    /// # Panics
    ///
    /// When the radio is [`boolean`](Self::boolean), or when a value isn't one the column takes,
    /// repeats another or mixes a boolean with other values, so that the panel fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<Label>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        let name = self.spec.field.name();
        assert!(
            !self.spec.is_yes_or_no(),
            "the `{name}` radio chooses Yes or No with `boolean`, which takes no other options"
        );
        assert!(
            self.spec.field.options_from().is_none(),
            "the options of the `{name}` radio are already set"
        );
        for (value, label) in options {
            let (value, sent) = serde_json::to_value(value).ok().and_then(choice).unwrap_or_else(|| {
                panic!("an option of the `{name}` radio must serialize to a string, a number or a boolean")
            });
            assert!(
                self.spec.options.is_empty() || self.spec.boolean == sent.is_boolean(),
                "the `{name}` radio mixes boolean options with other values"
            );
            self.spec.boolean = sent.is_boolean();
            // The browser sends what `choice` sends, so that is what the column must decode.
            assert!(
                V::decode(sent).is_some(),
                "the option `{value}` of the `{name}` radio isn't a value of its column"
            );
            assert!(
                self.spec.options.iter().all(|option| option.value != value),
                "the `{name}` radio has two options with the value `{value}`"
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
    /// When the radio has options already, so that the panel fails to boot.
    #[track_caller]
    pub fn boolean(mut self) -> Self
    where
        V: Boolean,
    {
        let name = self.spec.field.name();
        assert!(
            !self.spec.fixed && !self.spec.boolean && self.spec.field.options_from().is_none(),
            "the `{name}` radio has two sources of options: keep one, such as `options` or `boolean`"
        );
        self.spec.boolean = true;
        self.spec.allow_options();
        self
    }

    /// Gets the options from the value of another field of the form, or of several, as
    /// [`Select::options_with`](super::select::Select::options_with) does:
    ///
    /// ```ignore
    /// Radio::new(Order::shipping_method)
    ///     .options_with(Order::shipping_country, |country: String| async move { Ok(shipping_methods(&country)) })
    /// ```
    ///
    /// The page loads the options for the parent's value, and again a moment after it changes, which drops a choice
    /// that the new options don't include. A write may only choose among the options of the parents' values, and an
    /// edit may keep the choice and the parents that the record holds.
    ///
    /// # Panics
    ///
    /// When the options are already set or some are disabled, or when a parent is the field's own column, so that the
    /// panel fails to boot.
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
            "the options of the `{name}` radio are already set"
        );
        assert!(
            !self.spec.field.disables_options(),
            "the `{name}` radio disables options, which `options_with` loads for each request"
        );
        let options = OptionsFrom::new(name, "radio", parents, options);
        self.spec.field.set_options_from(options);
        self.spec.settle_details();
        self
    }

    /// Sets the option the create page starts with checked, which a create also writes when the
    /// input leaves the field out, such as `"public"`, `2` or `true`.
    ///
    /// # Panics
    ///
    /// When the value isn't one the column takes, so that the panel fails to boot.
    #[track_caller]
    pub fn default<O: Serialize>(mut self, value: O) -> Self {
        let name = self.spec.field.name();
        let (_, value) = serde_json::to_value(value)
            .ok()
            .and_then(choice)
            .filter(|(_, sent)| V::decode(sent.clone()).is_some())
            .unwrap_or_else(|| panic!("the default of the `{name}` radio isn't a value of its column"));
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
        self.spec.field.set_default_with(default, |value| {
            let (_, sent) = serde_json::to_value(value).ok().and_then(choice)?;
            V::decode(sent.clone()).map(|_| sent)
        });
        self
    }
}

impl<M, V> Radio<M, V> {
    /// Shows text under the labels of some options, as `(value, text)` pairs, such as
    /// `[("private", "Only you can see it.")]`, before or after the options. The panel fails to boot
    /// when a value isn't one of the options.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to a string, a number or a boolean.
    #[track_caller]
    pub fn descriptions<O: Serialize, D: Into<Label>>(
        mut self,
        descriptions: impl IntoIterator<Item = (O, D)>,
    ) -> Self {
        for (value, text) in descriptions {
            let value = self.spec.option_value(value, "a description");
            self.spec.descriptions.insert(value, text.into());
        }
        self.spec.settle_details();
        self
    }

    /// Draws each option as a card, with its icon, its label and its description. The whole card chooses it, and
    /// [`columns`](Self::columns) sets cards beside each other.
    pub fn cards(mut self) -> Self {
        self.spec.cards = true;
        self.spec.settle_details();
        self
    }

    /// Shows an icon on the [`cards`](Self::cards) of some options, as `(value, icon)` pairs, such as
    /// `[("express", Icon::Zap)]`, before or after the options. The panel fails to boot when a value
    /// isn't one of the options, or without `cards`.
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

    /// Lays the options out in a row, beside each other, rather than stacked.
    pub fn inline(mut self) -> Self {
        self.spec.inline = true;
        self
    }

    /// Lays the options out in `columns` columns, as `columns(2)`, of which the container shows as
    /// many as keep 14rem each, or `Responsive::new(1).from(ContainerSize::Md, 3)`. Below the first, the options stack.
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

    /// Shows the options that `disabled` holds for, given each option's value as text and the request's
    /// [`Offer`], its user and locale, but keeps the user from choosing them, which the server refuses
    /// too. The panel asks it on each request, for the page's schema and for the save:
    ///
    /// ```ignore
    /// .disabled_options_with(|value, offer| value == "sent" && !offer.user::<User>().is_some_and(User::is_editor))
    /// ```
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
            "the `{}` radio loads its options, which it can't disable",
            self.spec.field.name()
        );
        let values = self.spec.values();
        self.spec.field.set_disabled_options(values, Arc::new(disabled));
        self
    }
}

impl RadioSpec {
    // A disabled option stays among those that the rule allows: the request's `disabled_options_with` refuses it.
    fn allow_options(&mut self) {
        let allowed = labelled(self.values(), &self.options, &self.option_labels);
        self.field.rules_mut().one_of_options(allowed, false);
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
                panic!("{what} of the `{name}` radio is for a value that isn't a string, a number or a boolean")
            })
    }

    fn settle_details(&mut self) {
        let details = [
            ("a description", self.descriptions.keys().collect()),
            ("an icon", self.icons.keys().collect()),
        ];
        let sources = "`options`, `enum_options`, `boolean` or `options_with`";
        let given = self.fixed || self.boolean || self.field.options_from().is_some();
        let problem = options_problem(&self.field, given, sources, &self.values(), details);
        self.field.set_option_problem(problem);
    }

    // Whether `boolean` gave the radio its two choices, rather than options of booleans.
    fn is_yes_or_no(&self) -> bool {
        self.boolean && !self.fixed
    }

    fn values(&self) -> Vec<String> {
        if self.is_yes_or_no() {
            return vec![true.to_string(), false.to_string()];
        }
        self.options.iter().map(|option| option.value.clone()).collect()
    }

    fn to_builtin(&self) -> schema::Radio {
        let mut options = self.options.clone();
        self.option_labels.relabel_options(&mut options);
        schema::Radio {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            options,
            options_from: self.field.options_from().map(OptionsFrom::to_schema),
            descriptions: self
                .descriptions
                .iter()
                .map(|(value, text)| (value.clone(), text.text()))
                .collect(),
            cards: self.cards,
            icons: if self.cards {
                self.icons.clone()
            } else {
                BTreeMap::new()
            },
            boolean: self.boolean,
            inline: self.inline,
            columns: self.columns,
            grid_direction: self.grid_direction,
            // The request's `FieldAccess` gives those of `disabled_options_with`.
            disabled_options: Vec::new(),
        }
    }
}

field!(Radio<V>, RadioSpec);

pub(super) fn choice(value: Value) -> Option<(String, Value)> {
    match value {
        Value::Bool(boolean) => Some((boolean.to_string(), Value::Bool(boolean))),
        value => as_text(value).map(|text| (text.clone(), Value::String(text))),
    }
}

#[cfg(test)]
mod tests {
    use laravel::validation::{Rule, ValidationError};
    use serde::Deserialize;
    use serde_json::{Map, json};

    use super::*;
    use crate::form::fields::readers::{EDITOR, Reader, WRITER, save, seen};
    use crate::form::{Form, FormComponentSpec, Operation, SchemaError};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;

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

        fn encode(input: Visibility) -> Value {
            serde_json::to_value(input).unwrap()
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
        serde_json::to_value(radio.spec.to_schema()).unwrap()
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
        for absent in ["descriptions", "cards", "icons", "boolean", "inline", "nullable"] {
            assert!(schema.get(absent).is_none(), "{absent}");
        }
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
        assert_eq!(schema(radio)["inline"], true);
        assert!(!visibility().spec.inline);
    }

    #[test]
    fn descriptions_are_keyed_by_the_options_values() {
        let radio = visibility().descriptions([(Visibility::Private, "Only you.")]);
        assert_eq!(schema(radio)["descriptions"], json!({ "private": "Only you." }));
        let radio = priority().descriptions([(3, "Today."), (1, "Some day.")]);
        assert_eq!(
            schema(radio)["descriptions"],
            json!({ "1": "Some day.", "3": "Today." })
        );
    }

    #[test]
    fn a_description_is_for_an_option() {
        let form = Form::<Post>::new().components((visibility().descriptions([("secret", "Nobody.")]),));
        assert_eq!(
            form.spec.check(&[]),
            Err(SchemaError::UnmatchedOption {
                field: ["visibility"],
                detail: "a description",
                value: "secret".into(),
            })
        );
    }

    #[test]
    fn cards_draw_the_icons_of_the_options() {
        let radio = visibility().cards().icons([(Visibility::Private, Icon::Lock)]);
        let shown = schema(radio);
        assert_eq!(shown["cards"], true);
        assert_eq!(shown["icons"], json!({ "private": "lock" }));

        let plain = schema(visibility().icons([(Visibility::Private, Icon::Lock)]));
        assert!(plain.get("icons").is_none(), "a plain radio button draws no icon");
    }

    #[test]
    fn descriptions_may_come_before_the_options() {
        let radio = Radio::<Post, _>::new(VISIBILITY)
            .descriptions([(Visibility::Public, "Everyone.")])
            .options([(Visibility::Public, "Public"), (Visibility::Private, "Private")]);
        assert_eq!(schema(radio)["descriptions"], json!({ "public": "Everyone." }));
        let form = Form::<Post>::new().components((Radio::<Post, _>::new(VISIBILITY)
            .descriptions([(Visibility::Public, "Everyone.")])
            .options([(Visibility::Public, "Public")]),));
        assert_eq!(form.spec.check(&[]), Ok(()));
    }

    #[test]
    fn a_boolean_radio_sends_booleans() {
        let radio = Radio::new(Post::PUBLISHED)
            .boolean()
            .descriptions([(false, "Hidden.")])
            .default(true);
        let schema = schema(radio);
        assert!(
            schema.get("options").is_none(),
            "the renderer labels `true` and `false` in the page's locale"
        );
        assert_eq!(schema["descriptions"], json!({ "false": "Hidden." }));
        assert_eq!(schema["boolean"], true);
        assert_eq!(schema["default"], json!(true));

        let labelled = Radio::new(Post::PUBLISHED).options([(true, "Live"), (false, "Draft")]);
        assert!(labelled.spec.boolean);
        assert!(!visibility().spec.boolean);
    }

    #[test]
    #[should_panic(expected = "the `published` radio mixes boolean options with other values")]
    fn boolean_options_are_all_booleans() {
        let _ = Radio::<Post, _>::new(Post::PUBLISHED).options([(json!(true), "Yes"), (json!("no"), "No")]);
    }

    #[test]
    #[should_panic(expected = "the option `true` of the `title` radio isn't a value of its column")]
    fn a_boolean_option_needs_a_bool_column() {
        let _ = Radio::<Post, _>::new(Post::TITLE).options([(true, "Yes")]);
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
    fn options_add_up() {
        let radio = Radio::<Post, _>::new(PRIORITY)
            .options([(1, "Low")])
            .options([(2, "High")]);
        assert_eq!(
            schema(radio)["options"],
            json!([{ "value": "1", "label": "Low" }, { "value": "2", "label": "High" }])
        );
    }

    #[test]
    #[should_panic(expected = "the `priority` radio has two options with the value `1`")]
    fn a_value_is_one_option_across_calls() {
        let _ = priority().options([(1, "Again")]);
    }

    #[test]
    #[should_panic(expected = "the `published` radio chooses Yes or No with `boolean`, which takes no other options")]
    fn a_boolean_radio_has_its_options() {
        let _ = Radio::new(Post::PUBLISHED).boolean().options([(true, "Open")]);
    }

    #[test]
    #[should_panic(expected = "the `published` radio has two sources of options")]
    fn options_leave_no_room_for_boolean() {
        let _ = Radio::new(Post::PUBLISHED).options([(true, "Open")]).boolean();
    }

    #[test]
    fn a_radio_without_options_fails_the_boot() {
        let form = Form::<Post>::new().components((Radio::<Post, _>::new(VISIBILITY),));
        assert_eq!(
            form.spec.check(&[]),
            Err(SchemaError::NoOptions {
                field: ["visibility"],
                sources: "`options`, `enum_options`, `boolean` or `options_with`",
            })
        );
        let form = Form::<Post>::new().components((Radio::new(Post::PUBLISHED).boolean(),));
        assert_eq!(form.spec.check(&[]), Ok(()));
    }

    #[test]
    #[should_panic(expected = "the `tags` radio chooses one value, but its column holds a list")]
    fn a_list_column_takes_a_multiple_select() {
        let _ = Radio::<Post, _>::new(Post::TAGS);
    }

    fn errors<V: 'static>(radio: Radio<Post, V>, value: Value) -> Vec<String> {
        let form = Form::<Post>::new().components((radio,));
        let mut input = Map::new();
        input.insert(form.fields().next().unwrap().name().into(), value);
        let no_unique = |_| -> Rule { unreachable!("no field is unique") };
        match ready(form.spec.rules(Operation::Edit, no_unique).validate(&input)) {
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

        let published = || Radio::new(Post::PUBLISHED).boolean();
        assert!(errors(published(), json!(true)).is_empty());
        assert!(errors(published(), json!(false)).is_empty());
        assert_eq!(
            errors(published(), json!("maybe")),
            ["The selected published is invalid."]
        );
    }

    #[test]
    fn a_disabled_option_shows_but_is_refused() {
        let invalid = || Err(vec!["The selected priority is invalid.".to_owned()]);
        let form = Form::<Post>::new().components((priority().disabled_options_with(|value, offer| {
            value == "3" && offer.user::<Reader>().is_some_and(|reader| !reader.editor)
        }),));
        assert_eq!(seen(&form, &WRITER)["disabledOptions"], json!(["3"]));
        assert_eq!(save(&form, &WRITER, None, json!(3)), invalid());
        assert_eq!(save(&form, &WRITER, None, json!(2)), Ok(()));
        assert!(seen(&form, &EDITOR).get("disabledOptions").is_none());
        assert_eq!(save(&form, &EDITOR, None, json!(3)), Ok(()));
        let record = Map::from_iter([("priority".to_owned(), json!(3))]);
        assert_eq!(
            save(&form, &WRITER, Some(&record), json!("3")),
            Ok(()),
            "the record's own"
        );
        let before = Form::<Post>::new().components((Radio::new(PRIORITY)
            .disabled_options_with(|value, _| value == "1")
            .options([(2, "Normal"), (1, "Low")]),));
        assert_eq!(save(&before, &WRITER, None, json!(1)), invalid());
    }

    #[test]
    fn options_lay_out_in_columns() {
        let laid_out = schema(priority().columns(3).grid_direction(GridDirection::Column));
        assert_eq!(
            (&laid_out["columns"], &laid_out["gridDirection"]),
            (&json!({ "default": 1, "md": 2, "2xl": 3 }), &json!("column"))
        );
    }

    #[test]
    fn options_follow_another_field() {
        let radio = Radio::new(PRIORITY).options_with(Post::TITLE, |_: String| async { Ok([(1, "Low")]) });
        let schema = schema(radio);
        assert_eq!(schema["optionsFrom"], "title");
        assert!(schema.get("options").is_none());
    }

    #[test]
    #[should_panic(expected = "the options of the `priority` radio are already set")]
    fn options_have_one_source() {
        let _ = priority().options_with(Post::TITLE, |_: String| async { Ok([(1, "Low")]) });
    }

    #[test]
    #[should_panic(expected = "the `priority` radio loads its options, which it can't disable")]
    fn options_of_another_field_cant_be_disabled() {
        let _ = Radio::<Post, _>::new(PRIORITY)
            .options_with(Post::TITLE, |_: String| async { Ok([(1, "Low")]) })
            .disabled_options_with(|value, _| value == "1");
    }
}
