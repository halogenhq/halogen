use std::any::Any;
use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::select::{OptionsFrom, Parents, as_text, labelled, options_problem};
use crate::form::field::DisabledFn;
use crate::form::{DefaultWith, Field, FormValue, List, MAX_ITEMS_FOR_PROCESSING, Offer, RelatedValue, field};
use crate::i18n::{KeyLabels, Label};
use crate::model_column::ModelColumn;
use crate::options::{EnumColumn, HasIcon, enum_options};
use crate::resource::RecordOptions;
use crate::resource::engine::plugin_values::PluginValue;
use laravel::validation::Rule;

use crate::form::RuleKind;
use crate::schema::{self, GridDirection, Icon, OptionGroup, Relationship, Responsive, SelectOption};

/// A choice of several options shown as checkboxes, bound to a list column of type `V`, such as
/// `Json<Vec<String>>`, that a form can write (see [`FormValue`]) and that serializes. It writes the
/// checked options' values as the list. Unlike a multiple [`Select`](super::select::Select), it
/// shows every option at once, so it suits a few of them. [`belongs_to_many`](Self::belongs_to_many)
/// checks the records of a related model instead, and [`related`](Self::related) the options of a
/// [`RelatedValue`] for each record. A write that sends more than [`MAX_ITEMS_FOR_PROCESSING`] values
/// is a `422` before anything reads them (see [`max_items_for_processing`](Self::max_items_for_processing)).
///
/// ```ignore
/// CheckboxList::new(Meetup::audiences)
///     .options([("beginners", "Beginners"), ("experts", "Experts")])
///     .columns(2)
///     .bulk_toggleable()
/// CheckboxList::belongs_to_many(Post::tags, Tag::name)
/// CheckboxList::related("permissions", RoleAbilities)
/// ```
pub struct CheckboxList<M, V> {
    spec: CheckboxListSpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct CheckboxListSpec {
    field: Field,
    options: Vec<SelectOption>,
    option_groups: Vec<OptionGroup>,
    group_labels: KeyLabels<usize>,
    option_labels: KeyLabels<String>,
    // Whether `options`, `enum_options` or `option_groups` gave the options, which a query may leave empty.
    fixed: bool,
    // Whether a related value gives the options for each record and request.
    record_options: bool,
    columns: Responsive<u8>,
    bulk_toggleable: bool,
    grid_direction: Option<GridDirection>,
    searchable: bool,
    descriptions: BTreeMap<String, Label>,
    cards: bool,
    icons: BTreeMap<String, Icon>,
    min_items: Option<u32>,
    max_items: Option<u32>,
}

impl<M, V> std::fmt::Debug for CheckboxList<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CheckboxList")
            .field("bulk_toggleable", &self.spec.bulk_toggleable)
            .field("searchable", &self.spec.searchable)
            .field("record_options", &self.spec.record_options)
            .field("min_items", &self.spec.min_items)
            .field("max_items", &self.spec.max_items)
            .finish_non_exhaustive()
    }
}

impl<M, V: FormValue> CheckboxList<M, V> {
    /// A list of checkboxes that writes `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: List + Serialize + DeserializeOwned,
    {
        Self::with_field(Field::of(&column, V::NULLABLE))
    }

    /// A list of the options that `value`, a [`RelatedValue`] whose `OPTIONS` is true, gives for each record and
    /// request, whose value it keeps in rows of its own under `name`, as a role's abilities in a plugin's table:
    /// `value` loads, checks and saves it as for a [`CustomField::related`](crate::custom::CustomField::related)
    /// field, in the save's transaction. The page loads the options from the field's options route, for the record
    /// that it shows, and the View page shows the list with its checkboxes disabled.
    ///
    /// A save refuses a value that is neither an option nor held by the record, or a disabled option that the record
    /// doesn't hold, before `value`'s [`check`](RelatedValue::check). The options come from `value` alone, so the list
    /// takes no `options`, `enum_options`, `option_groups`, `descriptions` or `disabled_options_with`.
    ///
    /// # Panics
    ///
    /// When `value`'s `OPTIONS` is false, so that the panel fails to boot.
    #[track_caller]
    pub fn related<R>(name: &'static str, value: R) -> Self
    where
        M: Any + Send + Sync,
        R: RelatedValue<M, Value = V>,
        V: List,
    {
        assert!(
            R::OPTIONS,
            "the `{name}` checkbox list offers the options of `{}`, whose `OPTIONS` is false: set it, and give the \
             value its `options`",
            std::any::type_name::<R>()
        );
        let mut list = Self::with_field(Field::new(name, V::NULLABLE));
        list.spec
            .field
            .set_related(Arc::new(PluginValue::new(name, Arc::new(value))));
        list.spec.record_options = true;
        list.spec.settle_details();
        list
    }

    #[track_caller]
    pub(super) fn for_relation(name: &'static str, options: RecordOptions) -> Self {
        let mut list = Self::with_field(Field::new(name, V::NULLABLE));
        list.spec.field.set_relationship(options);
        list.spec.settle_details();
        list
    }

    pub(super) fn options_mut(&mut self) -> &mut RecordOptions {
        self.spec
            .field
            .relationship_mut()
            .expect("a checkbox list of a related model's records has its relationship")
    }

    fn with_field(mut field: Field) -> Self {
        field.set_json_schema(V::json_schema);
        field.set_default(Value::Array(Vec::new()));
        field.set_max_items_for_processing(MAX_ITEMS_FOR_PROCESSING);
        let mut spec = CheckboxListSpec {
            field,
            options: Vec::new(),
            option_groups: Vec::new(),
            group_labels: KeyLabels::default(),
            fixed: false,
            record_options: false,
            option_labels: KeyLabels::default(),
            columns: Responsive::default(),
            bulk_toggleable: false,
            grid_direction: None,
            searchable: false,
            descriptions: BTreeMap::new(),
            cards: false,
            icons: BTreeMap::new(),
            min_items: None,
            max_items: None,
        };
        spec.settle_details();
        Self {
            spec,
            model: PhantomData,
        }
    }

    /// Adds options as `(value, label)` pairs after the ones the list has, shown in this order before the groups, and
    /// allows only their values. A value serializes to a string or a number of the type of the column's items, as in
    /// `[("rust", "Rust")]` or `[(1, "Low"), (2, "High")]`. A label reads in the
    /// request's locale.
    ///
    /// # Panics
    ///
    /// When the list loads its options, or when a value isn't one the column takes or repeats another, so that the
    /// panel fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<Label>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        self.spec.assert_fixed_options();
        let options = self.choices(options);
        self.spec.options.extend(options);
        self.spec.fixed = true;
        self.spec.allow_options();
        self
    }

    /// Adds the options of a list of a type that implements [`HasOptions`](crate::HasOptions), such
    /// as `Json<Vec<Audience>>` for an enum `Audience`: each of its values, labelled by its
    /// [`HasLabel`](crate::HasLabel), in their order.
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

    /// Adds groups of options under headings, as `(heading, options)` pairs, each group's options as
    /// [`options`](Self::options) takes them, after the groups the list has, and shown after any options without a
    /// group, as a [`Select`](super::select::Select)'s `option_groups` are. A heading
    /// reads in the request's locale. A value is one option across the groups.
    ///
    /// # Panics
    ///
    /// As [`options`](Self::options) does.
    #[track_caller]
    pub fn option_groups<G, I, O, L>(mut self, groups: impl IntoIterator<Item = (G, I)>) -> Self
    where
        G: Into<Label>,
        I: IntoIterator<Item = (O, L)>,
        O: Serialize,
        L: Into<Label>,
    {
        self.spec.assert_fixed_options();
        for (label, options) in groups {
            let options = self.choices(options);
            let label = self.spec.group_labels.add(self.spec.option_groups.len(), label.into());
            self.spec.option_groups.push(OptionGroup { label, options });
        }
        self.spec.fixed = true;
        self.spec.allow_options();
        self
    }

    /// Gets the options from the value of another field of the form, or of several, as
    /// [`Select::options_with`](super::select::Select::options_with) does:
    ///
    /// ```ignore
    /// CheckboxList::new(Customer::delivery_days)
    ///     .options_with(Customer::country, |country: String| async move { Ok(delivery_days(&country)) })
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
        self.spec.assert_fixed_options();
        assert!(
            !self.spec.fixed,
            "the options of the `{name}` checkbox list are already set"
        );
        assert!(
            !self.spec.field.disables_options(),
            "the `{name}` checkbox list disables options, which `options_with` loads for each request"
        );
        let options = OptionsFrom::new(name, "checkbox list", parents, options);
        self.spec.field.set_options_from(options);
        self.spec.settle_details();
        self
    }

    /// Sets the options that the create page starts with checked, which a create also writes when
    /// the input leaves the field out, such as `["rust"]`.
    ///
    /// # Panics
    ///
    /// When the value isn't a list that the column takes, so that the panel fails to boot.
    #[track_caller]
    pub fn default<O: Serialize>(mut self, values: impl IntoIterator<Item = O>) -> Self {
        let name = self.spec.field.name();
        let value = list_value::<V, O>(values)
            .unwrap_or_else(|| panic!("the default of the `{name}` checkbox list isn't a value of its column"));
        self.spec.field.set_default(value);
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(async |user: &User| Ok(user.topics.clone()))`. A create also writes it
    /// when the input leaves the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens. An error of
    /// `default` answers the page.
    pub fn default_with<U, I, O>(
        mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = I> + Send + Sync + 'static,
    ) -> Self
    where
        U: Send + Sync + 'static,
        I: IntoIterator<Item = O>,
        O: Serialize,
    {
        self.spec
            .field
            .set_default_with(default, |values| list_value::<V, O>(values));
        self
    }

    #[track_caller]
    fn choices<O: Serialize, L: Into<Label>>(
        &mut self,
        options: impl IntoIterator<Item = (O, L)>,
    ) -> Vec<SelectOption> {
        let name = self.spec.field.name();
        let mut choices: Vec<SelectOption> = Vec::new();
        for (value, label) in options {
            let value = serde_json::to_value(value).ok().and_then(as_text).unwrap_or_else(|| {
                panic!("an option of the `{name}` checkbox list must serialize to a string or a number")
            });
            // The browser sends the checked options' values as text, in a list.
            assert!(
                V::decode(Value::Array(vec![Value::String(value.clone())])).is_some(),
                "the option `{value}` of the `{name}` checkbox list isn't a value of its column"
            );
            assert!(
                self.spec
                    .values()
                    .iter()
                    .chain(choices.iter().map(|option| &option.value))
                    .all(|known| *known != value),
                "the `{name}` checkbox list has two options with the value `{value}`"
            );
            let label = self.spec.option_labels.add(value.clone(), label.into());
            choices.push(SelectOption::new(value, label));
        }
        choices
    }
}

impl<M, V> CheckboxList<M, V> {
    /// Lays the checkboxes out in columns: a number, of which the container shows as many as keep 14rem each, or
    /// [`Responsive`] of them. Each is at least one, and the list has one column below the first.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.columns = columns.into().into_responsive();
        self
    }

    /// Offers to check or uncheck every option at once, and those of each group.
    pub fn bulk_toggleable(mut self) -> Self {
        self.spec.bulk_toggleable = true;
        self
    }

    /// Fills the columns in `direction`: across, row by row, by default, or down with
    /// `GridDirection::Column`.
    pub fn grid_direction(mut self, direction: GridDirection) -> Self {
        self.spec.grid_direction = Some(direction);
        self
    }

    /// Adds a search box above the options, which shows only those whose label, description or heading holds each word
    /// that is typed.
    pub fn searchable(mut self) -> Self {
        self.spec.searchable = true;
        self
    }

    /// Shows text under the labels of some options, as `(value, text)` pairs, such as
    /// `Audience::descriptions()` from `#[derive(HasDescription)]`, before or after the options. The
    /// panel fails to boot when a value isn't one of the options.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to a string or a number, or when the list is a related value's, whose options
    /// carry their own descriptions.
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
    /// When a value doesn't serialize to a string or a number, or when the list is a related value's, whose options
    /// carry their own icons.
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

    /// Shows the options for which `disabled` holds, given the option's value as text and the request's
    /// [`Offer`], its user and locale, but lets the user check none of them, which the server refuses too. The panel
    /// asks it on each request, for the page's schema and for the save:
    ///
    /// ```ignore
    /// .disabled_options_with(|value, offer| value == "print" && !offer.user::<User>().is_some_and(User::is_editor))
    /// ```
    ///
    /// # Panics
    ///
    /// When the list is a relationship's or loads its options with [`options_with`](Self::options_with), or is a
    /// related value's, whose options disable their own, so that the panel fails to boot.
    #[track_caller]
    pub fn disabled_options_with(
        mut self,
        disabled: impl Fn(&str, &Offer<'_>) -> bool + Send + Sync + 'static,
    ) -> Self {
        let name = self.spec.field.name();
        assert!(
            self.spec.field.relationship().is_none()
                && !self.spec.record_options
                && self.spec.field.options_from().is_none(),
            "the `{name}` checkbox list loads its options, which it can't disable"
        );
        let disabled: Arc<DisabledFn> = Arc::new(disabled);
        self.spec.field.set_disabled_options(self.spec.values(), disabled);
        self
    }

    /// Requires at least `count` checked options, with the `min_items` rule.
    pub fn min_items(mut self, count: u32) -> Self {
        self.spec.min_items = Some(count);
        self.spec.field.rules_mut().add_with_keyword(
            RuleKind::MinItems,
            Rule::min_items(count as usize),
            "minItems",
            count.into(),
        );
        self
    }

    /// Allows at most `count` checked options, with the `max_items` rule. The renderer stops offering
    /// more once `count` are checked.
    pub fn max_items(mut self, count: u32) -> Self {
        self.spec.max_items = Some(count);
        self.spec.field.rules_mut().add_with_keyword(
            RuleKind::MaxItems,
            Rule::max_items(count as usize),
            "maxItems",
            count.into(),
        );
        self
    }

    /// Sets how many values the input may hold, rather than [`MAX_ITEMS_FOR_PROCESSING`]: a write
    /// that sends more is a `422` on the field before anything reads them.
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.spec.field.set_max_items_for_processing(items);
        self
    }
}

impl CheckboxListSpec {
    fn fixed_options(&self) -> impl Iterator<Item = &SelectOption> {
        self.options
            .iter()
            .chain(self.option_groups.iter().flat_map(|group| &group.options))
    }

    fn values(&self) -> Vec<String> {
        self.fixed_options().map(|option| option.value.clone()).collect()
    }

    #[track_caller]
    fn assert_fixed_options(&self) {
        let name = self.field.name();
        assert!(
            self.field.relationship().is_none(),
            "the `{name}` checkbox list gets its options from its relationship"
        );
        assert!(
            !self.record_options,
            "the `{name}` checkbox list gets its options from its related value"
        );
        assert!(
            self.field.options_from().is_none(),
            "the `{name}` checkbox list gets its options from `options_with`"
        );
    }

    #[track_caller]
    fn option_value<O: Serialize>(&self, value: O, what: &str) -> String {
        let name = self.field.name();
        assert!(
            !self.record_options,
            "{what} of the `{name}` checkbox list comes with its related value's option"
        );
        serde_json::to_value(value).ok().and_then(as_text).unwrap_or_else(|| {
            panic!("{what} of the `{name}` checkbox list is for a value that isn't a string or a number")
        })
    }

    // A disabled option stays among those that the rule allows: the request's `disabled_options_with` refuses it.
    fn allow_options(&mut self) {
        let allowed = labelled(self.values(), self.fixed_options(), &self.option_labels);
        self.field.rules_mut().one_of_options(allowed, true);
        self.field.set_disabled_values(self.values());
        self.settle_details();
    }

    fn settle_details(&mut self) {
        let values = self.values();
        let details = [
            ("a description", self.descriptions.keys().collect()),
            ("an icon", self.icons.keys().collect()),
        ];
        let given = self.fixed
            || self.record_options
            || self.field.relationship().is_some()
            || self.field.options_from().is_some();
        let problem = options_problem(
            &self.field,
            given,
            "`options`, `enum_options`, `option_groups` or `options_with`",
            &values,
            details,
        );
        self.field.set_option_problem(problem);
    }

    fn detailed(&self, options: &[SelectOption]) -> Vec<SelectOption> {
        let mut options = options.to_vec();
        self.option_labels.relabel_options(&mut options);
        options
    }

    fn to_builtin(&self) -> schema::CheckboxList {
        schema::CheckboxList {
            field: self.field.base(),
            options: self.detailed(&self.options),
            option_groups: self
                .option_groups
                .iter()
                .enumerate()
                .map(|(index, group)| OptionGroup {
                    label: self.group_labels.text(&index).unwrap_or_else(|| group.label.clone()),
                    options: self.detailed(&group.options),
                })
                .collect(),
            columns: self.columns,
            bulk_toggleable: self.bulk_toggleable,
            grid_direction: self.grid_direction,
            searchable: self.searchable,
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
            // The request's `FieldAccess` gives those of `disabled_options_with`.
            disabled_options: Vec::new(),
            min_items: self.min_items,
            max_items: self.max_items,
            relationship: self.field.relationship().map(|options| Relationship {
                title_attribute: options.title().into(),
                ..Relationship::default()
            }),
            record_options: self.record_options,
            options_from: self.field.options_from().map(OptionsFrom::to_schema),
        }
    }
}

field!(CheckboxList<V>, CheckboxListSpec);

fn list_value<V: FormValue, O: Serialize>(values: impl IntoIterator<Item = O>) -> Option<Value> {
    values
        .into_iter()
        .map(|value| serde_json::to_value(value).ok().and_then(as_text).map(Value::String))
        .collect::<Option<Vec<_>>>()
        .map(Value::Array)
        .filter(|value| V::decode(value.clone()).is_some())
}

#[cfg(test)]
mod tests {
    use laravel::db::Json;
    use laravel::validation::{InvalidInput, Rule, Rules, ValidationError};
    use serde_json::{Map, json};

    use super::*;
    use crate::form::{FieldAccess, Form, FormComponentSpec, FormInput, Operation, SchemaError};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;
    use crate::resource::{Write, WriteKind};
    use crate::schema::ContainerSize;

    struct Column<T>(&'static str, PhantomData<T>);

    impl<T> ModelColumn<Post> for Column<T> {
        type Value = T;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    const IDS: Column<Vec<i64>> = Column("ids", PhantomData);

    fn tags() -> CheckboxList<Post, Json<Vec<String>>> {
        CheckboxList::new(Post::TAGS).options([("rust", "Rust"), ("php", "PHP"), ("go", "Go")])
    }

    fn schema<V: 'static>(list: CheckboxList<Post, V>) -> Value {
        serde_json::to_value(list.spec.to_schema()).unwrap()
    }

    #[test]
    fn options_keep_their_order_in_columns() {
        let schema = schema(tags().columns(Responsive::default().from(ContainerSize::Md, 3)));
        assert_eq!(schema["component"], "CheckboxList");
        assert_eq!(schema["options"][0], json!({ "value": "rust", "label": "Rust" }));
        assert_eq!(schema["columns"], json!({ "md": 3 }));
        assert_eq!(schema["default"], json!([]));
        for absent in ["bulkToggleable", "relationship", "nullable"] {
            assert!(schema.get(absent).is_none(), "{absent}");
        }
        let bulk = self::schema(tags().columns(0).bulk_toggleable().default(["go"]));
        assert_eq!(bulk["columns"], json!({ "default": 1 }));
        assert_eq!(bulk["bulkToggleable"], true);
        assert_eq!(bulk["default"], json!(["go"]));
    }

    #[test]
    #[should_panic(expected = "the option `x` of the `ids` checkbox list isn't a value of its column")]
    fn an_option_must_be_a_value_of_the_columns_items() {
        let _ = CheckboxList::<Post, _>::new(IDS).options([("x", "X")]);
    }

    #[test]
    #[should_panic(expected = "the `tags` checkbox list has two options with the value `rust`")]
    fn options_are_unique() {
        let _ = CheckboxList::<Post, _>::new(Post::TAGS).options([("rust", "Rust"), ("rust", "Again")]);
    }

    #[test]
    fn options_add_up() {
        let list = CheckboxList::<Post, _>::new(Post::TAGS)
            .options([("rust", "Rust")])
            .options([("go", "Go")]);
        assert_eq!(
            schema(list)["options"],
            json!([{ "value": "rust", "label": "Rust" }, { "value": "go", "label": "Go" }])
        );
    }

    #[test]
    #[should_panic(expected = "the `tags` checkbox list has two options with the value `rust`")]
    fn a_value_is_one_option_across_calls() {
        let _ = tags().options([("rust", "Again")]);
    }

    #[test]
    fn a_list_without_options_fails_the_boot() {
        let form = Form::<Post>::new().components((CheckboxList::<Post, _>::new(Post::TAGS),));
        assert_eq!(
            form.spec.check(&[]),
            Err(SchemaError::NoOptions {
                field: ["tags"],
                sources: "`options`, `enum_options`, `option_groups` or `options_with`",
            })
        );
    }

    #[test]
    #[should_panic(expected = "the default of the `ids` checkbox list isn't a value of its column")]
    fn a_default_is_a_list_of_values() {
        let _ = CheckboxList::<Post, _>::new(IDS).default(["x"]);
    }

    fn errors<V: 'static>(list: CheckboxList<Post, V>, value: Value) -> Vec<String> {
        let form = Form::<Post>::new().components((list,));
        let input = Map::from_iter([("tags".to_owned(), value)]);
        let no_unique = |_| -> Rule { unreachable!("no field is unique") };
        match ready(form.spec.rules(Operation::Edit, no_unique).validate(&input)) {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn only_a_list_of_options_is_valid() {
        assert!(errors(tags(), json!(["rust", "go"])).is_empty());
        assert!(errors(tags(), json!([])).is_empty());
        assert_eq!(
            errors(tags(), json!(["rust", "java"])),
            ["The selected tags is invalid."]
        );
        assert_eq!(errors(tags(), json!("rust")).len(), 1);
        assert_eq!(errors(tags().required(), json!([])), ["The tags field is required."]);
    }

    /// Who reads a form in these tests: an editor may choose every option.
    struct Reader {
        editor: bool,
    }

    fn access_of<V: 'static>(list: CheckboxList<Post, V>, reader: &Reader) -> (Form<Post>, FieldAccess) {
        let form = Form::<Post>::new().components((list,));
        let access = ready(form.spec.access(reader)).unwrap();
        (form, access)
    }

    fn save(form: &Form<Post>, reader: &Reader, value: Value) -> Result<(), Vec<String>> {
        let input = Map::from_iter([("tags".to_owned(), value)]);
        let saved = ready(FormInput::validate(
            &form.spec,
            Operation::Edit,
            reader,
            Write::unversioned(WriteKind::Form, input),
            None,
            Rules::new(),
            &[],
            |_| -> Rule { unreachable!("no field is unique") },
        ));
        saved.map(|_| ()).map_err(|error| {
            let invalid = error.downcast_ref::<InvalidInput>().expect("an error bag");
            invalid.errors().values().flatten().cloned().collect()
        })
    }

    #[test]
    fn a_disabled_option_is_the_users_and_the_save_refuses_it() {
        let list = || {
            tags().disabled_options_with(|value, offer| {
                assert_eq!((offer.field(), offer.locale()), ("tags", "en"));
                value == "php" && offer.user::<Reader>().is_some_and(|reader| !reader.editor)
            })
        };
        let writer = Reader { editor: false };
        let (form, access) = access_of(list(), &writer);
        let schema = serde_json::to_value(form.spec.to_schema_for(&access)).unwrap();
        assert_eq!(schema["components"][0]["disabledOptions"], json!(["php"]));
        assert_eq!(save(&form, &writer, json!(["rust", "go"])), Ok(()));
        assert_eq!(
            save(&form, &writer, json!(["rust", "php"])),
            Err(vec!["The selected tags is invalid.".to_owned()])
        );

        let editor = Reader { editor: true };
        let (form, access) = access_of(list(), &editor);
        let schema = serde_json::to_value(form.spec.to_schema_for(&access)).unwrap();
        assert!(schema["components"][0].get("disabledOptions").is_none());
        assert_eq!(save(&form, &editor, json!(["rust", "php"])), Ok(()));
        assert!(
            serde_json::to_value(form.spec.to_schema()).unwrap()["components"][0]
                .get("disabledOptions")
                .is_none(),
            "a schema without a request disables nothing"
        );
    }

    #[test]
    fn option_groups_show_under_headings_after_the_options() {
        let list = CheckboxList::<Post, _>::new(Post::TAGS)
            .options([("web", "Website")])
            .option_groups([("Print", [("print", "Quarterly"), ("flyer", "Flyer")])])
            .disabled_options_with(|value, _| value == "flyer");
        let (form, access) = access_of(list, &Reader { editor: false });
        let schema = serde_json::to_value(form.spec.to_schema_for(&access)).unwrap();
        let list = &schema["components"][0];
        assert_eq!(list["options"], json!([{ "value": "web", "label": "Website" }]));
        assert_eq!(
            list["optionGroups"],
            json!([{ "label": "Print", "options": [
                { "value": "print", "label": "Quarterly" },
                { "value": "flyer", "label": "Flyer" },
            ] }])
        );
        assert_eq!(list["disabledOptions"], json!(["flyer"]));
        let reader = Reader { editor: false };
        assert_eq!(save(&form, &reader, json!(["web", "print"])), Ok(()));
        assert!(save(&form, &reader, json!(["print", "flyer"])).is_err());
        assert!(save(&form, &reader, json!(["fax"])).is_err());
    }

    #[test]
    #[should_panic(expected = "the `tags` checkbox list has two options with the value `rust`")]
    fn a_grouped_value_is_one_option() {
        let _ = tags().option_groups([("Again", [("rust", "Rust")])]);
    }

    /// The abilities of a role, as a plugin keeps them: what the editor lacks shows disabled.
    struct Abilities;

    impl RelatedValue<Post> for Abilities {
        type Value = Vec<String>;

        const OPTIONS: bool = true;

        async fn load(&self, records: &[&Post], _: &crate::form::Read) -> laravel::Result<Vec<Vec<String>>> {
            Ok(records.iter().map(|_| vec!["PostPolicy::update".to_owned()]).collect())
        }

        async fn options(&self, _: Option<&Post>, _: &Offer<'_>) -> laravel::Result<crate::form::RelatedOptions> {
            Ok(crate::form::RelatedOptions::new())
        }

        async fn save(
            &self,
            _: &Post,
            _: Vec<String>,
            _: &crate::form::Save<'_>,
        ) -> laravel::Result<Option<crate::form::Change>> {
            Ok(None)
        }
    }

    #[test]
    fn a_related_value_gives_the_options_for_each_record() {
        let list = CheckboxList::<Post, Vec<String>>::related("permissions", Abilities)
            .searchable()
            .columns(3);
        let form = Form::<Post>::new().components((list,));
        assert_eq!(form.spec.check(&[]), Ok(()));
        let schema = serde_json::to_value(form.spec.to_schema()).unwrap();
        let list = &schema["components"][0];
        assert_eq!(
            (&list["recordOptions"], &list["searchable"]),
            (&json!(true), &json!(true))
        );
        assert!(list.get("options").is_none());
        assert!(form.spec.fields().next().unwrap().related_value().is_some());
    }

    #[test]
    #[should_panic(expected = "the `permissions` checkbox list gets its options from its related value")]
    fn a_related_list_takes_no_options_of_its_own() {
        let _ = CheckboxList::<Post, Vec<String>>::related("permissions", Abilities).options([("a", "A")]);
    }

    struct Tags;

    impl RelatedValue<Post> for Tags {
        type Value = Vec<String>;

        async fn load(&self, records: &[&Post], _: &crate::form::Read) -> laravel::Result<Vec<Vec<String>>> {
            Ok(records.iter().map(|_| Vec::new()).collect())
        }

        async fn save(
            &self,
            _: &Post,
            _: Vec<String>,
            _: &crate::form::Save<'_>,
        ) -> laravel::Result<Option<crate::form::Change>> {
            Ok(None)
        }
    }

    #[test]
    #[should_panic(expected = "whose `OPTIONS` is false")]
    fn a_related_list_needs_a_value_that_offers_options() {
        let _ = CheckboxList::<Post, Vec<String>>::related("tags", Tags);
    }

    #[test]
    fn counts_bound_the_checked_options() {
        let list = || tags().min_items(2).max_items(2);
        assert_eq!(
            (schema(list())["minItems"].clone(), schema(list())["maxItems"].clone()),
            (json!(2), json!(2))
        );
        assert!(errors(list(), json!(["rust", "go"])).is_empty());
        assert_eq!(errors(list(), json!(["rust"])).len(), 1);
        assert_eq!(errors(list(), json!(["rust", "go", "php"])).len(), 1);
    }

    #[test]
    fn options_are_searched_described_and_laid_out() {
        let list = schema(
            tags()
                .searchable()
                .descriptions([("rust", "Systems, safely.")])
                .grid_direction(GridDirection::Column),
        );
        assert_eq!(
            (&list["searchable"], &list["descriptions"], &list["gridDirection"]),
            (&json!(true), &json!({ "rust": "Systems, safely." }), &json!("column"))
        );
    }

    #[test]
    fn a_description_is_for_an_option_whichever_comes_first() {
        let before = CheckboxList::<Post, _>::new(Post::TAGS)
            .descriptions([("rust", "Systems, safely.")])
            .options([("rust", "Rust"), ("go", "Go")]);
        assert_eq!(schema(before)["descriptions"], json!({ "rust": "Systems, safely." }));

        let form = Form::<Post>::new().components((tags().descriptions([("java", "Not offered.")]),));
        assert_eq!(
            form.spec.check(&[]),
            Err(SchemaError::UnmatchedOption {
                field: ["tags"],
                detail: "a description",
                value: "java".into(),
            })
        );
    }

    #[test]
    fn more_values_than_the_list_processes_are_a_422_before_any_is_read() {
        let write = |list: CheckboxList<Post, Json<Vec<String>>>, count: usize| {
            let form = Form::<Post>::new().components((list,));
            let values = vec![json!("rust"); count];
            form.spec.dehydrate(
                Operation::Edit,
                Map::from_iter([("tags".to_owned(), json!(values))]),
                None,
            )
        };
        assert!(write(tags(), MAX_ITEMS_FOR_PROCESSING).is_ok());
        let error = write(tags(), MAX_ITEMS_FOR_PROCESSING + 1).unwrap_err();
        assert_eq!(error.status().as_u16(), 422);
        assert_eq!(error.to_string(), "The tags field has more than 500 items.");
        assert!(write(tags().max_items_for_processing(2), 3).is_err());
        assert!(write(tags().max_items_for_processing(600), 600).is_ok());
    }

    fn dependent() -> CheckboxList<Post, Json<Vec<String>>> {
        CheckboxList::new(Post::TAGS).options_with(Post::TITLE, |_: String| async { Ok([("rust", "Rust")]) })
    }

    #[test]
    fn options_follow_another_field() {
        let schema = schema(dependent());
        assert_eq!(schema["optionsFrom"], "title");
        assert!(schema.get("options").is_none());
    }

    #[test]
    #[should_panic(expected = "the options of the `tags` checkbox list are already set")]
    fn options_have_one_source() {
        let _ = tags().options_with(Post::TITLE, |_: String| async { Ok([("rust", "Rust")]) });
    }

    #[test]
    #[should_panic(expected = "the `tags` checkbox list gets its options from `options_with`")]
    fn options_of_another_field_take_no_fixed_ones() {
        let _ = dependent().options([("go", "Go")]);
    }

    #[test]
    fn options_of_another_field_take_no_descriptions() {
        let form = Form::<Post>::new().components((dependent().descriptions([("rust", "Systems")]),));
        assert_eq!(
            form.spec.check(&[]),
            Err(SchemaError::UnmatchedOption {
                field: ["tags"],
                detail: "a description",
                value: "rust".into(),
            })
        );
    }
}
