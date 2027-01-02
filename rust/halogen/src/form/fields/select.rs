// One file, since each part reads the same options.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::ExactDuration;
use laravel::time::{Timestamp, civil};
use laravel::validation::{InvalidInput, Rule};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::Icon;
use crate::codes::{CodeOptions, unique};
use crate::form::with_attribute;
use crate::form::word;
use crate::form::{
    DefaultWith, Field, FieldRef, FormSpec, FormValue, ItemKeys, List, MAX_ITEMS_FOR_PROCESSING, MorphOptions, Offer,
    Operation, RuleKind, SchemaError, field, fields_of_page, item_fields, item_fields_of_page, shown_item_fields,
};
use crate::i18n::{KeyLabels, Label};
use crate::model_column::{Boolean, Marker, ModelColumn, StandardCode};
use crate::options::{EnumColumn, enum_options};
use crate::resource::BoxFuture;
use crate::schema::{self, CodeKind, OptionGroup, SelectOption, SelectPosition};
use crate::table::option_text;

/// A choice among options, bound to a column of type `V` that a form can write (see [`FormValue`])
/// and that serializes. On a list column, such as `Json<Vec<String>>`, it chooses several, and a
/// write that sends more than [`MAX_ITEMS_FOR_PROCESSING`] of them is a `422` before anything reads
/// them (see [`max_items_for_processing`](Self::max_items_for_processing)). A
/// [`relationship`](Self::relationship) select chooses a record of the related model `R` instead.
///
/// ```ignore
/// Select::new(Post::status).options([("draft", "Draft"), ("published", "Published")]).required()
/// Select::new(Post::tags).options([("rust", "Rust"), ("php", "PHP")]).multiple().searchable()
/// Select::new(Post::status).enum_options()
/// Select::new(Post::city_id).options_with(Post::country_id, |country: i64| async move {
///     let cities = City::query().filter(City::country_id.eq(country)).get().await?;
///     Ok(cities.into_iter().map(|city| (city.id, city.name)))
/// })
/// ```
pub struct Select<M, V, R = ()> {
    pub(super) spec: SelectSpec,
    model: Marker<(M, V, R)>,
}

pub(super) struct SelectSpec {
    pub(super) field: Field,
    options: Vec<SelectOption>,
    option_groups: Vec<OptionGroup>,
    group_labels: KeyLabels<usize>,
    option_labels: KeyLabels<String>,
    codes: Option<CodeOptions>,
    // Whether `options`, `enum_options` or `option_groups` gave the options, which a query may leave empty.
    fixed: bool,
    descriptions: BTreeMap<String, Label>,
    icons: BTreeMap<String, Icon>,
    boolean: bool,
    searchable: bool,
    multiple: bool,
    min_items: Option<u32>,
    max_items: Option<u32>,
    pub(super) preload: bool,
    presentation: schema::Select,
    words: Words,
}

impl<M, V, R> std::fmt::Debug for Select<M, V, R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Select")
            .field("boolean", &self.spec.boolean)
            .field("searchable", &self.spec.searchable)
            .field("multiple", &self.spec.multiple)
            .field("min_items", &self.spec.min_items)
            .field("max_items", &self.spec.max_items)
            .field("preload", &self.spec.preload)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Default)]
struct Words {
    empty_message: Option<Label>,
    prefix: Option<Label>,
    suffix: Option<Label>,
}

impl Words {
    fn apply(&self, select: &mut schema::Select) {
        let text = |label: &Option<Label>| label.as_ref().map(Label::text);
        select.empty_message = text(&self.empty_message);
        select.prefix = text(&self.prefix);
        select.suffix = text(&self.suffix);
    }
}

impl<M, V: FormValue> Select<M, V> {
    /// A select that writes `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: Serialize + DeserializeOwned,
    {
        Self::with_field(Field::of(&column, V::NULLABLE))
    }

    /// Adds options as `(value, label)` pairs after the ones the select has, shown in this order,
    /// and allows only their values. A value serializes to a string or a number of the column's
    /// type, or of its items' type on a list column, as in `[(Status::Draft, "Draft")]` or
    /// `[(1, "Low"), (2, "High")]`.
    /// A label reads in the request's locale.
    ///
    /// # Panics
    ///
    /// When the select is [`boolean`](Self::boolean) or loads its options, or when a value isn't one
    /// the column takes or repeats another, so that the panel fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<Label>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        self.spec.assert_fixed_options();
        let options = self.choices(options);
        self.spec.options.extend(options);
        self.spec.fixed = true;
        self.spec.allow_options();
        self
    }

    /// Adds the options of a column whose type implements [`HasOptions`](crate::HasOptions), such as
    /// an enum, or whose list holds such a type: each of its values, labelled by its
    /// [`HasLabel`](crate::HasLabel), in their order. A form writes the value from its serde name.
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
    /// [`options`](Self::options) takes them, after the groups the select has, and shown after any
    /// options without a group. A heading reads as an option's label does. A value is one option across the groups.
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
        self.spec.fixed = true;
        for (label, options) in groups {
            let options = self.choices(options);
            let label = self.spec.group_labels.add(self.spec.option_groups.len(), label.into());
            self.spec.option_groups.push(OptionGroup { label, options });
        }
        self.spec.allow_options();
        self
    }

    /// Chooses between `true` and `false` on a `bool` column, which the renderer labels with the
    /// panel's messages `values.true` and `values.false`, "Yes" and "No" in English, and sends as
    /// booleans. For other labels, write
    /// `options([(true, "Open"), (false, "Closed")])`.
    ///
    /// # Panics
    ///
    /// When the select has options already, so that the panel fails to boot.
    #[track_caller]
    pub fn boolean(mut self) -> Self
    where
        V: Boolean,
    {
        self.spec.assert_no_options();
        self.spec.boolean = true;
        self.spec.allow_options();
        self
    }

    /// Shows the options for which `disabled` holds, given each option's value as the browser sends
    /// it (`"true"` and `"false"` on a [`boolean`](Self::boolean) select) and the request's [`Offer`],
    /// its user and locale, but doesn't let the user choose them, and a write may not choose them
    /// either. The panel asks it on each request, for the page's schema and for the save:
    ///
    /// ```ignore
    /// .disabled_options_with(|value, offer| value == "sent" && !offer.user::<User>().is_some_and(User::is_editor))
    /// ```
    ///
    /// # Panics
    ///
    /// When the server loads the options, with [`options_with`](Self::options_with) or
    /// [`search_results_with`](Self::search_results_with), so that the panel fails to boot.
    #[track_caller]
    pub fn disabled_options_with(
        mut self,
        disabled: impl Fn(&str, &Offer<'_>) -> bool + Send + Sync + 'static,
    ) -> Self {
        assert!(
            self.spec.boolean || !self.spec.loads_options(),
            "the `{}` select loads its options, which it can't disable",
            self.spec.field.name()
        );
        let values = self.spec.values();
        self.spec.field.set_disabled_options(values, Arc::new(disabled));
        self
    }

    /// In a list's items, shows the options that another item of the list chose but keeps them from
    /// being chosen, such as a speaker who already holds a slot. The field is
    /// [`distinct`](Self::distinct) too, so a write that chooses one option in two items is a `422`
    /// on the later item.
    pub fn distinct_sibling_options(mut self) -> Self {
        self.spec.presentation.distinct_sibling_options = true;
        self.distinct()
    }

    /// Gets the options from the value of another field of the form, `parents`, such as the cities
    /// of the chosen country, or from the values of several, as a tuple of columns, such as the
    /// rooms of the chosen venue and floor: `options` returns them as `(value, label)` pairs for the
    /// parent's value, or a tuple of the parents' values, as [`options`](Self::options) takes them.
    /// It runs on the server, so it may query the database.
    ///
    /// ```ignore
    /// Select::new(Post::subcategory_id).options_with(Post::category_id, |category: i64| async move { .. })
    /// Select::new(Booking::room_id)
    ///     .options_with((Booking::venue_id, Booking::floor), |(venue, floor): (i64, i32)| async move { .. })
    /// ```
    ///
    /// The select of a repeater's or a builder's item takes a field of the form around it with
    /// [`outer_field`](crate::form::outer_field), such as `outer_field(Trip::departure_id)`.
    ///
    /// The page loads the options from the panel's field-options endpoint, and again a moment after
    /// a parent's value changes, which drops a choice that the new options don't include. While a
    /// parent has no value, such as `null` or empty text, there are no options, and `options` isn't
    /// called.
    ///
    /// A write may only choose among the options of the parents' values that it writes, or on an
    /// edit that leaves a parent out, of the record's: any other value is a field error, and nothing
    /// is written. An edit may keep the choice and the parents that the record holds.
    ///
    /// # Panics
    ///
    /// When the options are already set, or when a parent is the select's own column, so that the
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
        self.spec.assert_no_options();
        assert!(
            !self.spec.field.disables_options(),
            "the `{name}` select disables options, which `options_from` can't load"
        );
        let options = OptionsFrom::new(name, "select", parents, options);
        self.spec.field.set_options_from(options);
        self.spec.settle_details();
        self
    }

    /// Finds the options as the user types: `search` takes the search text and returns the options
    /// that match it as `(value, label)` pairs, as [`options`](Self::options) takes them, such as the
    /// first 50 countries whose name holds it. It runs on the server, so it may query the database or
    /// another service, and the page asks the panel's field-options endpoint for them.
    ///
    /// The select labels its chosen values with
    /// [`option_label_with`](Select#method.option_label_with), which the edit page and every save
    /// need, so the panel fails to boot without it.
    ///
    /// # Panics
    ///
    /// When the options are already set, or when the select disables options, so that the panel fails
    /// to boot.
    #[track_caller]
    pub fn search_results_with<F, Fut, I, O, L>(mut self, search: F) -> Select<M, V, SearchResults>
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<I>> + Send + 'static,
        I: IntoIterator<Item = (O, L)>,
        O: Serialize,
        L: Into<String>,
    {
        let name = self.spec.field.name();
        self.spec.assert_no_options();
        assert!(
            !self.spec.field.disables_options(),
            "the `{name}` select disables options, which `search_results_with` finds as the user types"
        );
        let search = move |text: String| -> BoxFuture<'static, Vec<SelectOption>> {
            let found = search(text);
            Box::pin(async move {
                found
                    .await?
                    .into_iter()
                    .map(|(value, label)| {
                        let value = serde_json::to_value(value).ok().and_then(as_text).ok_or_else(|| {
                            laravel::abort_with(
                                500,
                                format!("an option of the `{name}` select must serialize to a string or a number"),
                            )
                        })?;
                        Ok(SelectOption::new(value, label))
                    })
                    .collect()
            })
        };
        *self.spec.field.search_options_mut() = Some(SearchOptions {
            search: Arc::new(search),
            labels: None,
        });
        self.spec.searchable = true;
        self.spec.presentation.search_results = true;
        self.spec.settle_details();
        self.retype()
    }

    /// Shows text under the labels of some options, as `(value, text)` pairs, such as
    /// `[(Visibility::Members, "Only signed-in members can read it.")]`, or an enum's
    /// `Visibility::descriptions()` through [`HasDescription`](crate::HasDescription), before or after
    /// the options. The panel fails to boot when a value isn't one of the options.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to a string or a number.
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

    /// Shows an icon before the labels of some options, as `(value, icon)` pairs, or an enum's
    /// `Visibility::icons()` through [`HasIcon`](crate::HasIcon), before or after the options. The
    /// panel fails to boot when a value isn't one of the options.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to a string or a number.
    #[track_caller]
    pub fn icons<O: Serialize>(mut self, icons: impl IntoIterator<Item = (O, Icon)>) -> Self {
        for (value, icon) in icons {
            let value = self.spec.option_value(value, "an icon");
            self.spec.icons.insert(value, icon);
        }
        self.spec.settle_details();
        self
    }

    // Searches the records of the model that another field of the form names.
    pub(super) fn of_morph(mut self, options: MorphOptions) -> Self {
        self.spec.field.set_morph(options);
        self.spec.searchable = true;
        self.spec.presentation.search_results = true;
        self.spec.settle_details();
        self
    }

    /// Lets the user order the options that they chose, which the field writes in that order, as
    /// the languages of a meetup, the first of which it is held in.
    pub fn reorderable(mut self) -> Self
    where
        V: List,
    {
        self.spec.presentation.reorderable = true;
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
            let value = serde_json::to_value(value)
                .ok()
                .and_then(as_text)
                .unwrap_or_else(|| panic!("an option of the `{name}` select must serialize to a string or a number"));
            // The browser sends the option's value as text, so that is what the column must decode.
            let input = Value::String(value.clone());
            let input = if self.spec.multiple {
                Value::Array(vec![input])
            } else {
                input
            };
            assert!(
                V::decode(input).is_some(),
                "the option `{value}` of the `{name}` select isn't a value of its column"
            );
            assert!(
                self.spec
                    .values()
                    .iter()
                    .chain(choices.iter().map(|option| &option.value))
                    .all(|known| *known != value),
                "the `{name}` select has two options with the value `{value}`"
            );
            let label = self.spec.option_labels.add(value.clone(), label.into());
            choices.push(SelectOption::new(value, label));
        }
        choices
    }
}

/// What a [`Select`] chooses among when its options are the codes of a standard, as
/// [`country`](Select::country)'s are.
#[derive(Debug)]
pub struct Codes;

impl<M, V: FormValue> Select<M, V> {
    /// A select of a time zone of the IANA database, such as `Asia/Ho_Chi_Minh`, with its offset from
    /// UTC. It writes the zone's name, and also takes a name that the database keeps for another,
    /// such as the `Asia/Saigon` that a browser may report.
    #[track_caller]
    pub fn time_zone<C>(column: C) -> Select<M, V, Codes>
    where
        C: ModelColumn<M, Value = V>,
        V: StandardCode,
    {
        Self::of_codes(&column, CodeKind::TimeZone)
    }

    /// A select of a country, which writes its two-letter code of ISO 3166-1, such as `VN`, and shows
    /// its name in the viewer's language.
    ///
    /// ```ignore
    /// Select::country(Venue::country_code).preferred(["VN", "SG"]).required()
    /// ```
    #[track_caller]
    pub fn country<C>(column: C) -> Select<M, V, Codes>
    where
        C: ModelColumn<M, Value = V>,
        V: StandardCode,
    {
        Self::of_codes(&column, CodeKind::Country)
    }

    /// A select of a currency, which writes its three-letter code of ISO 4217, such as `VND`, and
    /// shows its name in the viewer's language. It leaves out the codes of funds, metals and tests.
    #[track_caller]
    pub fn currency<C>(column: C) -> Select<M, V, Codes>
    where
        C: ModelColumn<M, Value = V>,
        V: StandardCode,
    {
        Self::of_codes(&column, CodeKind::Currency)
    }

    /// A select of a language, which writes its BCP 47 tag and shows its name in the viewer's
    /// language. It offers the languages of two letters, such as `vi`, and [`only`](Select::only)
    /// any tag, such as `pt-BR`.
    #[track_caller]
    pub fn language<C>(column: C) -> Select<M, V, Codes>
    where
        C: ModelColumn<M, Value = V>,
        V: StandardCode,
    {
        Self::of_codes(&column, CodeKind::Language)
    }

    #[track_caller]
    fn of_codes<C: ModelColumn<M, Value = V>>(column: &C, kind: CodeKind) -> Select<M, V, Codes> {
        let mut select = Self::with_field(Field::of(column, V::NULLABLE));
        select.spec.codes = Some(CodeOptions::new(kind));
        select.spec.allow_codes();
        select.retype()
    }
}

impl<M, V: FormValue> Select<M, V, Codes> {
    /// Offers these codes alone, as in `only(["VN", "SG", "TH"])`, which a write must be among. The
    /// list is then short enough to need no search, which [`searchable`](Self::searchable) adds
    /// back. The panel fails to boot when the standard has no such code.
    pub fn only<O: Into<String>>(mut self, codes: impl IntoIterator<Item = O>) -> Self {
        let only = unique(codes);
        self.spec.change_codes(|codes| codes.set_only(only));
        self
    }

    /// Shows these codes first, in this order, before the others in the order of their names. The
    /// panel fails to boot when the select doesn't offer one.
    pub fn preferred<O: Into<String>>(mut self, codes: impl IntoIterator<Item = O>) -> Self {
        let preferred = unique(codes);
        self.spec.change_codes(|codes| codes.set_preferred(preferred));
        self
    }
}

/// What a [`Select`] chooses among when [`search_results_with`](Select::search_results_with) finds
/// its options as the user types.
#[derive(Debug)]
pub struct SearchResults;

impl<M, V: FormValue> Select<M, V, SearchResults> {
    /// Labels each chosen value of a select whose options
    /// [`search_results_with`](Select::search_results_with) finds: `label` takes a value, as the
    /// column, or a list column's item, holds it, and returns its label, or `None` when it isn't one
    /// that the select offers, as in
    /// `option_label_with(|country: String| async move { Ok(COUNTRIES.contains(&country.as_str()).then_some(country)) })`.
    ///
    /// The edit page labels the record's values with it before any search, and a write may only
    /// choose values that it labels: any other is a field error, and nothing is written.
    pub fn option_label_with<O, F, Fut, L>(mut self, label: F) -> Self
    where
        O: DeserializeOwned + Send + 'static,
        F: Fn(O) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<Option<L>>> + Send + 'static,
        L: Into<String>,
    {
        let label = Arc::new(label);
        let labels = move |values: Vec<String>| -> BoxFuture<'static, Vec<SelectOption>> {
            let label = Arc::clone(&label);
            Box::pin(async move {
                let mut options = Vec::new();
                for value in values {
                    let Some(decoded) = decode_text::<O>(&value) else {
                        continue;
                    };
                    if let Some(text) = label(decoded).await? {
                        options.push(SelectOption::new(value, text));
                    }
                }
                Ok(options)
            })
        };
        if let Some(options) = self.spec.field.search_options_mut() {
            options.labels = Some(Arc::new(labels));
        }
        self
    }
}

impl<M, V: FormValue, R> Select<M, V, R> {
    #[track_caller]
    pub(super) fn for_column(name: &'static str) -> Self {
        Self::with_field(Field::new(name, V::NULLABLE))
    }

    fn with_field(mut field: Field) -> Self {
        field.set_json_schema(V::json_schema);
        if V::LIST {
            field.set_default(Value::Array(Vec::new()));
            field.set_max_items_for_processing(MAX_ITEMS_FOR_PROCESSING);
        } else if !V::NULLABLE {
            field.set_needs_choice();
        }
        let mut spec = SelectSpec {
            field,
            options: Vec::new(),
            option_groups: Vec::new(),
            codes: None,
            fixed: false,
            group_labels: KeyLabels::default(),
            option_labels: KeyLabels::default(),
            descriptions: BTreeMap::new(),
            icons: BTreeMap::new(),
            boolean: false,
            searchable: false,
            multiple: V::LIST,
            min_items: None,
            max_items: None,
            preload: false,
            presentation: schema::Select::default(),
            words: Words::default(),
        };
        spec.settle_details();
        Self {
            spec,
            model: PhantomData,
        }
    }

    /// Sets the option the create page starts with, which a create also writes when the input leaves
    /// the field out, such as `"draft"`; on a list column, the options, such as `["rust"]`. A
    /// required column needs one, unless the field is required on create.
    ///
    /// # Panics
    ///
    /// When the value isn't one the column takes, so that the panel fails to boot.
    #[track_caller]
    pub fn default<O: Serialize>(mut self, value: O) -> Self {
        let name = self.spec.field.name();
        let value = option_value::<V>(value, self.spec.multiple, self.spec.boolean)
            .unwrap_or_else(|| panic!("the default of the `{name}` select isn't a value of its column"));
        self.spec.field.set_default(value);
        self
    }

    /// Sets the option the create page starts with for the user who opens it, which `default`
    /// gives, as in `default_with(async |user: &User| Ok(user.id))` for the author of a new post. A
    /// create also writes it when the input leaves the field out, as with
    /// [`default`](Self::default). A relationship select starts labelled by the chosen record's
    /// title.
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
        let (multiple, boolean) = (self.spec.multiple, self.spec.boolean);
        self.spec
            .field
            .set_default_with(default, move |value| option_value::<V>(value, multiple, boolean));
        self
    }

    /// Lets the user choose several options. The column must be a list, such as `Json<Vec<String>>`,
    /// which a select on such a column always writes, so this states it where the form is read.
    pub fn multiple(self) -> Self
    where
        V: List,
    {
        self
    }

    /// Requires at least `count` options of a multiple select, with the `min_items` rule.
    pub fn min_items(mut self, count: u32) -> Self
    where
        V: List,
    {
        self.spec.min_items = Some(count);
        self.spec.field.rules_mut().add_with_keyword(
            RuleKind::MinItems,
            Rule::min_items(count as usize),
            "minItems",
            count.into(),
        );
        self
    }

    /// Allows at most `count` options of a multiple select, with the `max_items` rule. The renderer
    /// stops offering more once `count` are chosen.
    pub fn max_items(mut self, count: u32) -> Self
    where
        V: List,
    {
        self.spec.max_items = Some(count);
        self.spec.field.rules_mut().add_with_keyword(
            RuleKind::MaxItems,
            Rule::max_items(count as usize),
            "maxItems",
            count.into(),
        );
        self
    }

    /// Sets how many options a multiple select's input may hold, rather than
    /// [`MAX_ITEMS_FOR_PROCESSING`]: a write that sends more is a `422` on the field before anything
    /// reads them. It is separate from [`max_items`](Self::max_items), which validates the choice.
    pub fn max_items_for_processing(mut self, items: usize) -> Self
    where
        V: List,
    {
        self.spec.field.set_max_items_for_processing(items);
        self
    }
}

impl<M, V, R> Select<M, V, R> {
    fn retype<S>(self) -> Select<M, V, S> {
        Select {
            spec: self.spec,
            model: PhantomData,
        }
    }

    /// Lets the user filter the options by typing.
    pub fn searchable(mut self) -> Self {
        self.spec.searchable = true;
        self
    }

    /// Waits until the user's typing pauses for `debounce` before a search goes to the server,
    /// rather than the renderer's own pause, as in `search_debounce(Duration::from_millis(500))`.
    pub fn search_debounce(mut self, debounce: impl Into<ExactDuration>) -> Self {
        let debounce = debounce.into();
        self.spec.presentation.search_debounce = Some(u32::try_from(debounce.as_millis()).unwrap_or(u32::MAX));
        self
    }

    /// Shows `message` when there is no option to choose, or a search finds none, in place of the
    /// panel's.
    pub fn empty_message(mut self, message: impl Into<Label>) -> Self {
        self.spec.words.empty_message = Some(message.into());
        self
    }

    /// Keeps the user from going back to no choice once they made one, even when the column takes
    /// `null`: the list offers no empty option and the select no clear button.
    pub fn without_selectable_placeholder(mut self) -> Self {
        self.spec.presentation.without_selectable_placeholder = true;
        self
    }

    /// Opens the list on `position`'s side of the select, rather than below, or above where there is
    /// no room below.
    pub fn position(mut self, position: SelectPosition) -> Self {
        self.spec.presentation.position = Some(position);
        self
    }

    /// Shows text before the select, such as a unit's sign. It isn't part of the value.
    pub fn prefix(mut self, prefix: impl Into<Label>) -> Self {
        self.spec.words.prefix = Some(prefix.into());
        self
    }

    /// Shows text after the select. It isn't part of the value.
    pub fn suffix(mut self, suffix: impl Into<Label>) -> Self {
        self.spec.words.suffix = Some(suffix.into());
        self
    }

    /// Shows an icon before the select, after the [`prefix`](Self::prefix).
    pub fn prefix_icon(mut self, icon: Icon) -> Self {
        self.spec.presentation.prefix_icon = Some(icon);
        self
    }

    /// Shows an icon after the select, before the [`suffix`](Self::suffix).
    pub fn suffix_icon(mut self, icon: Icon) -> Self {
        self.spec.presentation.suffix_icon = Some(icon);
        self
    }
}

impl SelectSpec {
    #[track_caller]
    fn option_value<O: Serialize>(&self, value: O, what: &str) -> String {
        let name = self.field.name();
        serde_json::to_value(value)
            .ok()
            .and_then(as_text)
            .unwrap_or_else(|| panic!("{what} of the `{name}` select is for a value that isn't a string or a number"))
    }

    pub(super) fn settle_details(&mut self) {
        let values: Vec<String> = self.fixed_options().map(|option| option.value.clone()).collect();
        let details = [
            ("a description", self.descriptions.keys().collect()),
            ("an icon", self.icons.keys().collect()),
        ];
        let given = self.fixed || self.loads_options();
        let problem = self
            .code_problem()
            .or_else(|| options_problem(&self.field, given, SELECT_SOURCES, &values, details));
        self.field.set_option_problem(problem);
    }

    fn code_problem(&self) -> Option<SchemaError> {
        let codes = self.codes.as_ref()?;
        if let Some(code) = codes.unknown() {
            return Some(SchemaError::UnknownCode {
                field: [self.field.name()],
                code: code.clone(),
                standard: codes.standard(),
            });
        }
        let preferred = codes.preferred().iter().collect();
        unmatched_option(&self.field, codes.offered(), [("a place at the top", preferred)])
    }

    fn change_codes(&mut self, change: impl FnOnce(&mut CodeOptions)) {
        if let Some(codes) = &mut self.codes {
            change(codes);
            self.allow_codes();
        }
    }

    fn allow_codes(&mut self) {
        if let Some(codes) = &self.codes {
            self.field.rules_mut().one_of_codes(codes.clone(), self.multiple);
            self.settle_details();
        }
    }

    // Whether the options come from elsewhere than the fixed ones: `boolean`'s two, a standard's codes, or those that
    // the server loads.
    fn loads_options(&self) -> bool {
        self.boolean
            || self.codes.is_some()
            || self.field.options_from().is_some()
            || self.field.relationship().is_some()
            || self.field.search_options().is_some()
            || self.field.morph().is_some()
    }

    fn fixed_options(&self) -> impl Iterator<Item = &SelectOption> {
        self.options
            .iter()
            .chain(self.option_groups.iter().flat_map(|group| &group.options))
    }

    fn detailed(&self, options: &[SelectOption]) -> Vec<SelectOption> {
        let mut options = options.to_vec();
        self.option_labels.relabel_options(&mut options);
        for option in &mut options {
            if let Some(description) = self.descriptions.get(&option.value) {
                option.description = Some(description.text());
            }
            if let Some(icon) = self.icons.get(&option.value) {
                option.icon = Some(*icon);
            }
        }
        options
    }

    #[track_caller]
    fn assert_no_options(&self) {
        assert!(
            !self.fixed && !self.loads_options(),
            "the `{}` select has two sources of options: keep one, such as `options` or `options_with`",
            self.field.name()
        );
    }

    #[track_caller]
    fn assert_fixed_options(&self) {
        assert!(
            !self.loads_options(),
            "the `{}` select has options of another source, which fixed options can't join",
            self.field.name()
        );
    }

    fn values(&self) -> Vec<String> {
        if self.boolean {
            vec!["true".into(), "false".into()]
        } else {
            self.fixed_options().map(|option| option.value.clone()).collect()
        }
    }

    // A disabled option stays among those that the rule allows: the request's `disabled_options_with` refuses it.
    fn allow_options(&mut self) {
        let allowed = labelled(self.values(), self.fixed_options(), &self.option_labels);
        self.field.rules_mut().one_of_options(allowed, self.multiple);
        self.field.set_disabled_values(self.values());
        self.settle_details();
    }

    fn to_builtin(&self) -> schema::Select {
        let relationship = self.field.relationship();
        let mut presentation = self.presentation.clone();
        self.words.apply(&mut presentation);
        schema::Select {
            create_option_form: false,
            edit_option_form: false,
            table_select: false,
            field: self.field.base(),
            nullable: self.field.is_nullable(),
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
            // The request's `FieldAccess` gives those of `disabled_options_with`.
            disabled_options: Vec::new(),
            boolean: self.boolean,
            searchable: self.searchable || self.codes.as_ref().is_some_and(|codes| codes.only().is_none()),
            multiple: self.multiple,
            min_items: self.min_items,
            max_items: self.max_items,
            relationship: relationship.map(|options| schema::Relationship {
                title_attribute: options.title().into(),
                preload: self.preload,
                ignore_record: options.is_ignoring_record(),
            }),
            options_from: match (self.field.options_from(), self.field.morph()) {
                (Some(options), _) => Some(options.to_schema()),
                (None, Some(morph)) => Some(schema::OptionsFrom::Field(morph.kind.into())),
                (None, None) => None,
            },
            options_source: self.codes.as_ref().map(CodeOptions::to_schema),
            ..presentation
        }
    }
}

field!(Select<V, R>, SelectSpec);

/// A column type that a field's options can depend on (see [`Select::options_with`]), and the
/// type of the value that the options are loaded for: a nullable column's is the type inside the
/// `Option`, since a parent without a value has no options.
#[diagnostic::on_unimplemented(
    message = "a field's options can't depend on a column of type `{Self}`",
    label = "this column can't be the parent of a field's options",
    note = "`options_with` takes a column of text, a number, a boolean, a date or a timestamp, or an `Option` of one"
)]
pub trait ParentValue: FormValue {
    /// The value that the parent field's options submit.
    type Value;

    /// The value that the options are loaded for, or `None` when the input has no value, such as
    /// empty text.
    fn filled(input: Self::Input) -> Option<Self::Value>;
}

impl ParentValue for String {
    type Value = String;

    fn filled(input: String) -> Option<String> {
        (!input.is_empty()).then_some(input)
    }
}

macro_rules! parent_values {
    ($($ty:ty),* $(,)?) => {
        $(impl ParentValue for $ty {
            type Value = $ty;

            fn filled(input: $ty) -> Option<$ty> {
                Some(input)
            }
        })*
    };
}

parent_values!(bool, i16, i32, i64, f32, f64, Timestamp, civil::Date);

impl<T: ParentValue> ParentValue for Option<T> {
    type Value = T::Value;

    fn filled(input: Option<T::Input>) -> Option<T::Value> {
        input.and_then(T::filled)
    }
}

// The query string gives the JSON of a boolean or a number as text, which the column may not take.
fn parent_value<T: ParentValue>(value: Value) -> Option<T::Value> {
    let input = match value {
        Value::String(text) => {
            T::decode(Value::String(text.clone())).or_else(|| T::decode(serde_json::from_str(&text).ok()?))
        }
        value => T::decode(value),
    };
    T::filled(input?)
}

/// A field that another field's options depend on: a column of the `Form<M>` whose type is a [`ParentValue`],
/// or a field of the form around the item, from [`outer_field`](crate::form::outer_field). `K` only
/// tells the two apart and is always inferred.
#[diagnostic::on_unimplemented(
    message = "a field's options can't depend on `{Self}`",
    label = "this isn't a column that the options can depend on",
    note = "`options_with` takes a column of text, a number, a boolean, a date or a timestamp, or an `Option` of one"
)]
pub trait Parent<M, K> {
    /// The field's column type.
    type Column: ParentValue;

    /// The name that the options read the field with.
    fn name(&self) -> Cow<'static, str>;
}

impl<M, C> Parent<M, ()> for C
where
    C: ModelColumn<M>,
    C::Value: ParentValue,
{
    type Column = C::Value;

    fn name(&self) -> Cow<'static, str> {
        ModelColumn::name(self).into()
    }
}

impl<M, T: ParentValue> Parent<M, FieldRef<M, T>> for FieldRef<M, T> {
    type Column = T;

    fn name(&self) -> Cow<'static, str> {
        FieldRef::name(self).to_owned().into()
    }
}

/// The fields that a field's options depend on (see [`Select::options_with`]): one [`Parent`], such as
/// `Post::category_id`, or a tuple of 2 to 4 of them, such as `(Booking::venue_id, Booking::floor)`.
/// `K` only tells one field from a tuple and is always inferred.
#[diagnostic::on_unimplemented(
    message = "a field's options can't depend on `{Self}`",
    label = "this isn't a column, or a tuple of 2 to 4 columns, that the options can depend on",
    note = "`options_with` takes a column of text, a number, a boolean, a date or a timestamp, or an `Option` of one, or a tuple of 2 to 4 such columns"
)]
pub trait Parents<M, K> {
    /// What the options are loaded for: the column's [`ParentValue::Value`], or a tuple of them.
    type Value;

    /// The parents' names, in order.
    fn names(&self) -> Vec<Cow<'static, str>>;

    /// The parents' values, one input per parent, or `None` when the inputs aren't one per parent
    /// or one of them has no value.
    fn values(inputs: Vec<Value>) -> Option<Self::Value>;
}

impl<M, K, P: Parent<M, K>> Parents<M, (K,)> for P {
    type Value = <P::Column as ParentValue>::Value;

    fn names(&self) -> Vec<Cow<'static, str>> {
        vec![self.name()]
    }

    fn values(inputs: Vec<Value>) -> Option<Self::Value> {
        let [input] = <[Value; 1]>::try_from(inputs).ok()?;
        parent_value::<P::Column>(input)
    }
}

macro_rules! parents {
    ($($parent:ident $kind:ident $index:tt $input:ident),+) => {
        impl<M, $($parent, $kind),+> Parents<M, ($(($parent, $kind),)+)> for ($($parent,)+)
        where
            $($parent: Parent<M, $kind>,)+
        {
            type Value = ($(<$parent::Column as ParentValue>::Value,)+);

            fn names(&self) -> Vec<Cow<'static, str>> {
                vec![$(self.$index.name()),+]
            }

            fn values(inputs: Vec<Value>) -> Option<Self::Value> {
                let [$($input),+] = inputs.try_into().ok()?;
                Some(($(parent_value::<$parent::Column>($input)?,)+))
            }
        }
    };
}

parents!(A KA 0 a, B KB 1 b);
parents!(A KA 0 a, B KB 1 b, C KC 2 c);
parents!(A KA 0 a, B KB 1 b, C KC 2 c, D KD 3 d);

type LoadFn = dyn Fn(Vec<Value>) -> BoxFuture<'static, Vec<SelectOption>> + Send + Sync;

#[derive(Clone)]
pub(crate) struct OptionsFrom {
    parents: Vec<Cow<'static, str>>,
    load: Arc<LoadFn>,
}

impl OptionsFrom {
    // The options that `options` gives for the values of `parents`, of the field `name`, a `kind` such as "select".
    #[track_caller]
    pub(super) fn new<M, P, K, F, Fut, I, O, L>(name: &'static str, kind: &'static str, parents: P, options: F) -> Self
    where
        P: Parents<M, K>,
        F: Fn(P::Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<I>> + Send + 'static,
        I: IntoIterator<Item = (O, L)>,
        O: Serialize,
        L: Into<String>,
    {
        let names = parents.names();
        assert!(
            names.iter().all(|parent| parent != name),
            "the options of the `{name}` {kind} can't depend on the {kind} itself"
        );
        let load = move |parents: Vec<Value>| -> BoxFuture<'static, Vec<SelectOption>> {
            let Some(parents) = P::values(parents) else {
                return Box::pin(async { Ok(Vec::new()) });
            };
            let options = options(parents);
            Box::pin(async move {
                options
                    .await?
                    .into_iter()
                    .map(|(value, label)| {
                        let value = serde_json::to_value(value).ok().and_then(as_text).ok_or_else(|| {
                            laravel::abort_with(
                                500,
                                format!("an option of the `{name}` {kind} must serialize to a string or a number"),
                            )
                        })?;
                        Ok(SelectOption::new(value, label))
                    })
                    .collect()
            })
        };
        Self {
            parents: names,
            load: Arc::new(load),
        }
    }

    pub(super) fn to_schema(&self) -> schema::OptionsFrom {
        match self.parents.as_slice() {
            [parent] => schema::OptionsFrom::Field(parent.to_string()),
            parents => schema::OptionsFrom::Fields(parents.iter().map(ToString::to_string).collect()),
        }
    }

    pub(crate) fn parents(&self) -> impl Iterator<Item = &str> {
        self.parents.iter().map(Cow::as_ref)
    }

    /// The options for `parent`: the value of the field that they depend on, or a list of the values of several, in
    /// order.
    pub(crate) async fn options(&self, parent: Value) -> laravel::Result<Vec<SelectOption>> {
        let inputs = match (self.parents.len(), parent) {
            (1, parent) => vec![parent],
            (_, Value::Array(parents)) => parents,
            _ => Vec::new(),
        };
        (self.load)(inputs).await
    }
}

impl fmt::Debug for OptionsFrom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OptionsFrom")
            .field("parents", &self.parents)
            .finish_non_exhaustive()
    }
}

pub(crate) type SearchFn = dyn Fn(String) -> BoxFuture<'static, Vec<SelectOption>> + Send + Sync;
pub(crate) type LabelsFn = dyn Fn(Vec<String>) -> BoxFuture<'static, Vec<SelectOption>> + Send + Sync;

#[derive(Clone)]
pub(crate) struct SearchOptions {
    search: Arc<SearchFn>,
    labels: Option<Arc<LabelsFn>>,
}

impl SearchOptions {
    pub(crate) fn new(search: Arc<SearchFn>, labels: Arc<LabelsFn>) -> Self {
        Self {
            search,
            labels: Some(labels),
        }
    }

    pub(crate) fn is_labelled(&self) -> bool {
        self.labels.is_some()
    }

    pub(super) async fn labelled(&self, values: Vec<String>) -> laravel::Result<Vec<SelectOption>> {
        match &self.labels {
            Some(labels) if !values.is_empty() => labels(values).await,
            _ => Ok(Vec::new()),
        }
    }
}

impl fmt::Debug for SearchOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SearchOptions")
            .field("labelled", &self.is_labelled())
            .finish_non_exhaustive()
    }
}

pub(crate) async fn search_result_labels(field: &Field, value: &Value) -> laravel::Result<Option<Value>> {
    // A tag is its own label.
    let Some(options) = field.search_options().filter(|_| field.suggested_tags().is_none()) else {
        return Ok(None);
    };
    let labelled = options.labelled(texts(value)).await?;
    Ok(match value {
        Value::Array(_) if !labelled.is_empty() => Some(serde_json::to_value(labelled)?),
        Value::Array(_) => None,
        _ => labelled.into_iter().next().map(|option| Value::String(option.label)),
    })
}

pub(crate) async fn item_search_result_labels<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    values: &'a Map<String, Value>,
    operation: Operation,
) -> laravel::Result<Vec<(String, Value)>> {
    let mut chosen: BTreeMap<String, (&Field, Vec<Value>)> = BTreeMap::new();
    for item in shown_item_fields(fields, values, operation) {
        let (Some(_), Some(value)) = (item.field.search_options(), item.values.get(item.field.name())) else {
            continue;
        };
        let (_, values) = chosen.entry(item.path).or_insert_with(|| (item.field, Vec::new()));
        let held = match value {
            Value::Array(list) => list.as_slice(),
            value => std::slice::from_ref(value),
        };
        for value in held {
            if !value.is_null() && !values.contains(value) {
                values.push(value.clone());
            }
        }
    }
    let mut labels = Vec::new();
    for (path, (field, values)) in chosen {
        if let Some(label) = search_result_labels(field, &Value::Array(values)).await? {
            labels.push((path, label));
        }
    }
    Ok(labels)
}

pub(crate) async fn search_results(field: &Field, search: &str) -> laravel::Result<Option<Vec<SelectOption>>> {
    match field.search_options() {
        Some(options) => Ok(Some((options.search)(search.to_owned()).await?)),
        None => Ok(None),
    }
}

/// The options of `values`, which a field holds outside the page that it searched.
pub(crate) async fn value_labels(field: &Field, values: Vec<String>) -> laravel::Result<Option<Vec<SelectOption>>> {
    match field.search_options() {
        Some(options) => Ok(Some(options.labelled(values).await?)),
        None => Ok(None),
    }
}

fn decode_text<T: DeserializeOwned>(text: &str) -> Option<T> {
    serde_json::from_value(Value::String(text.to_owned()))
        .ok()
        .or_else(|| serde_json::from_str(text).ok())
}

impl FormSpec {
    pub(crate) async fn check_search_results(
        &self,
        operation: Operation,
        input: &Map<String, Value>,
        record: Option<&Map<String, Value>>,
    ) -> laravel::Result<()> {
        let mut errors = InvalidInput::new();
        // A related value checks its own value, whose new items no search finds yet.
        let fields = fields_of_page(self.fields(), operation).into_iter();
        for field in fields.filter(|field| field.related_value().is_none()) {
            let (Some(options), Some(value)) = (field.search_options(), input.get(field.name())) else {
                continue;
            };
            let stored = match operation {
                Operation::Create => None,
                Operation::Edit | Operation::View => record.and_then(|record| record.get(field.name())),
            };
            let chosen = texts(value);
            if chosen.is_empty() || stored.is_some_and(|stored| texts(stored) == chosen) {
                continue;
            }
            let labelled = options.labelled(chosen.clone()).await?;
            if chosen
                .iter()
                .any(|value| labelled.iter().all(|option| option.value != *value))
            {
                let label = field.field_rules().attribute(&field.label());
                errors.add(field.name(), with_attribute(&word("validation.in").await, &label));
            }
        }
        let held = match (operation, record) {
            (Operation::Edit | Operation::View, Some(record)) => item_fields(self.fields(), record),
            _ => Vec::new(),
        };
        for item in item_fields_of_page(self.fields(), input, operation) {
            let field = item.field;
            let (Some(options), Some(value)) = (field.search_options(), item.values.get(field.name())) else {
                continue;
            };
            let chosen = texts(value);
            // An item that one of the record's items matches keeps its choice.
            let kept = held.iter().any(|stored| {
                stored.path == item.path
                    && stored
                        .values
                        .get(field.name())
                        .is_some_and(|stored| texts(stored) == chosen)
            });
            if chosen.is_empty() || kept {
                continue;
            }
            let labelled = options.labelled(chosen.clone()).await?;
            if chosen
                .iter()
                .any(|value| labelled.iter().all(|option| option.value != *value))
            {
                let label = field.field_rules().attribute(&field.label());
                let key = format!("{}.{}", item.item, field.name());
                errors.add(key, with_attribute(&word("validation.in").await, &label));
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }

    // The choice that the record holds is checked too when the input changes a parent, so that a category can't change
    // under a subcategory of another.
    pub(crate) async fn check_dependent_options(
        &self,
        operation: Operation,
        input: &Map<String, Value>,
        keys: &ItemKeys,
        record: Option<&Map<String, Value>>,
    ) -> laravel::Result<()> {
        let record = record.filter(|_| operation != Operation::Create);
        let stored = |name: &str| record.and_then(|record| record.get(name));
        let kept = |name: &str, value: &Value| stored(name).is_some_and(|stored| texts(stored) == texts(value));
        let mut errors = InvalidInput::new();
        for field in fields_of_page(self.fields(), operation) {
            let Some(options) = field.options_from() else {
                continue;
            };
            let Some(value) = input.get(field.name()).or_else(|| stored(field.name())) else {
                continue;
            };
            let chosen = texts(value);
            if chosen.is_empty() {
                continue;
            }
            let parents: Vec<Value> = options
                .parents()
                .map(|parent| {
                    input
                        .get(parent)
                        .or_else(|| stored(parent))
                        .cloned()
                        .unwrap_or_default()
                })
                .collect();
            if kept(field.name(), value) && options.parents().zip(&parents).all(|(name, parent)| kept(name, parent)) {
                continue;
            }
            let offered = (options.load)(parents).await?;
            if chosen
                .iter()
                .any(|value| offered.iter().all(|option| option.value != *value))
            {
                let label = field.field_rules().attribute(&field.label());
                errors.add(field.name(), with_attribute(&word("validation.in").await, &label));
            }
        }
        let held = record
            .map(|record| item_fields(self.fields(), record))
            .unwrap_or_default();
        // Changing a field of the form checks the items that read it, sent or not.
        let left_out: Map<String, Value> = self
            .fields()
            .filter(|field| !input.contains_key(field.name()))
            .filter(|field| field.items().is_some_and(|items| !items.names_read_around().is_empty()))
            .filter_map(|field| Some((field.name().to_owned(), stored(field.name())?.clone())))
            .collect();
        let sent = item_fields_of_page(self.fields(), input, operation);
        for item in sent
            .into_iter()
            .chain(item_fields_of_page(self.fields(), &left_out, operation))
        {
            let field = item.field;
            let (Some(options), Some(value)) = (field.options_from(), item.values.get(field.name())) else {
                continue;
            };
            let chosen = texts(value);
            if chosen.is_empty() {
                continue;
            }
            // A related record keeps a parent that its item leaves out, as of a field that the user may not change.
            let related = |item: &str| record.and_then(|record| keys.stored(self, item, record));
            let parents: Vec<Value> = options
                .parents()
                .map(|name| {
                    let form = |name: &str| input.get(name).or_else(|| stored(name));
                    item.read(name, form, related).cloned().unwrap_or_default()
                })
                .collect();
            // An item that one of the record's items matches, choice and parents, keeps its choice.
            let kept = held.iter().any(|held| {
                held.path == item.path
                    && held
                        .values
                        .get(field.name())
                        .is_some_and(|stored| texts(stored) == chosen)
                    && options.parents().zip(&parents).all(|(name, value)| {
                        held.read(name, stored, |_| None).map(texts).unwrap_or_default() == texts(value)
                    })
            });
            if kept {
                continue;
            }
            let offered = (options.load)(parents).await?;
            if chosen
                .iter()
                .any(|value| offered.iter().all(|option| option.value != *value))
            {
                let label = field.field_rules().attribute(&field.label());
                let key = format!("{}.{}", item.item, field.name());
                errors.add(key, with_attribute(&word("validation.in").await, &label));
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }
}

// The values that a choice field holds, one or many.
pub(crate) fn texts(value: &Value) -> Vec<String> {
    match value {
        Value::Array(items) => items.iter().filter_map(option_text).collect(),
        value => option_text(value).into_iter().collect(),
    }
}

pub(super) fn option_value<V: FormValue>(value: impl Serialize, multiple: bool, boolean: bool) -> Option<Value> {
    match serde_json::to_value(value) {
        Ok(Value::Array(items)) if multiple => items
            .into_iter()
            .map(|item| as_text(item).map(Value::String))
            .collect::<Option<_>>()
            .map(Value::Array),
        Ok(Value::Bool(value)) if boolean => Some(Value::Bool(value)),
        Ok(value) if !multiple => as_text(value).map(Value::String),
        _ => None,
    }
    .filter(|value| V::decode(value.clone()).is_some())
}

pub(super) fn as_text(value: Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

// The setters that give a select its options, which the boot names to a select that has none.
const SELECT_SOURCES: &str =
    "`options`, `enum_options`, `option_groups`, `boolean`, `options_with` or `search_results_with`";

// What keeps a choice field from booting: no setter of `sources` was `given`, or a detail is for a value that none of
// its `values` holds. A source that gives no option, such as a query that finds no record, is the data's, not a problem.
pub(super) fn options_problem<'a>(
    field: &Field,
    given: bool,
    sources: &'static str,
    values: &[String],
    details: impl IntoIterator<Item = (&'static str, Vec<&'a String>)>,
) -> Option<SchemaError> {
    if !given {
        return Some(SchemaError::NoOptions {
            field: [field.name()],
            sources,
        });
    }
    unmatched_option(field, values, details)
}

// The first value among `details`, such as ("a description", the values that `descriptions` named), that
// no option holds, for the form's check at boot.
pub(super) fn unmatched_option<'a>(
    field: &Field,
    values: &[String],
    details: impl IntoIterator<Item = (&'static str, Vec<&'a String>)>,
) -> Option<SchemaError> {
    details.into_iter().find_map(|(detail, named)| {
        let value = named.into_iter().find(|value| !values.contains(value))?;
        Some(SchemaError::UnmatchedOption {
            field: [field.name()],
            detail,
            value: value.clone(),
        })
    })
}

pub(super) fn labelled<'a>(
    values: impl IntoIterator<Item = String>,
    options: impl IntoIterator<Item = &'a SelectOption>,
    catalog: &KeyLabels<String>,
) -> Vec<(String, Label)> {
    let words: BTreeMap<&str, &str> = options
        .into_iter()
        .map(|option| (option.value.as_str(), option.label.as_str()))
        .collect();
    values
        .into_iter()
        .map(|value| {
            let label = catalog.label_or(&value, words.get(value.as_str()).copied().unwrap_or_default());
            (value, label)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use laravel::db::Json;
    use laravel::validation::{Rule, Rules, ValidationError};
    use serde::Deserialize;
    use serde_json::{Map, json};

    use super::*;
    use crate::form::fields::readers::{EDITOR, Reader, WRITER, save, seen};
    use crate::form::{
        CheckboxList, FieldAccess, Form, FormComponent, FormComponentSpec, FormInput, Operation, Radio, Repeater,
        TextInput, ToggleButtons, Wording, located, outer_field,
    };
    use crate::i18n::tests::localized as application;
    use crate::model_column::fixtures::{Comment, Post};
    use crate::options::fixtures::Status as Stage;
    use crate::ready::ready;
    use crate::resource::{Write, WriteKind};
    use crate::{HasLabel, HasOptions};

    struct Column<T>(&'static str, PhantomData<fn() -> T>);

    impl<T> Clone for Column<T> {
        fn clone(&self) -> Self {
            *self
        }
    }

    impl<T> Copy for Column<T> {}

    impl<T> ModelColumn<Post> for Column<T> {
        type Value = T;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    enum Status {
        Draft,
        Published,
    }

    impl FormValue for Status {
        type Input = Status;

        fn decode(value: Value) -> Option<Status> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Status) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    const STATUS: Column<Status> = Column("status", PhantomData);
    const PRIORITY: Column<Option<i64>> = Column("priority", PhantomData);

    fn status() -> Select<Post, Status> {
        Select::new(STATUS).options([(Status::Published, "Published"), (Status::Draft, "Draft")])
    }

    fn tags() -> Select<Post, Json<Vec<String>>> {
        Select::new(Post::TAGS)
            .options([("rust", "Rust"), ("php", "PHP"), ("go", "Go")])
            .multiple()
            .searchable()
    }

    fn schema<V: 'static, R>(select: Select<Post, V, R>) -> Value {
        serde_json::to_value(select.spec.to_schema()).unwrap()
    }

    #[test]
    fn options_keep_their_order() {
        let schema = schema(status().required());
        assert_eq!(schema["component"], "Select");
        assert_eq!(schema["required"], true);
        assert_eq!(
            schema["options"],
            json!([{ "value": "published", "label": "Published" }, { "value": "draft", "label": "Draft" }])
        );
        assert!(schema.get("multiple").is_none());
        assert!(schema.get("searchable").is_none());
        assert!(schema.get("relationship").is_none());
    }

    #[test]
    fn number_options_keep_their_order_too() {
        let select = Select::new(PRIORITY).options([(3, "Urgent"), (2, "High"), (1, "Low")]);
        assert_eq!(
            schema(select)["options"],
            json!([
                { "value": "3", "label": "Urgent" },
                { "value": "2", "label": "High" },
                { "value": "1", "label": "Low" },
            ])
        );
    }

    #[test]
    fn a_list_column_is_multiple() {
        let select = tags();
        assert_eq!(select.spec.field.default_value(), Some(&json!([])));
        let schema = schema(select);
        assert_eq!(schema["multiple"], true);
        assert_eq!(schema["searchable"], true);
        assert_eq!(schema["default"], json!([]));
        assert!(!Select::<Post, _>::new(PRIORITY).spec.multiple);
        assert!(
            Select::<Post, _>::new(Column::<Option<Json<Vec<i64>>>>("ids", PhantomData))
                .spec
                .multiple
        );
        assert!(
            Select::<Post, _>::new(Column::<Vec<i64>>("ids", PhantomData))
                .spec
                .multiple
        );
    }

    #[test]
    #[should_panic(expected = "the option `archived` of the `status` select isn't a value of its column")]
    fn an_option_must_be_a_value_of_the_column() {
        let _ = Select::<Post, _>::new(STATUS).options([("draft", "Draft"), ("archived", "Archived")]);
    }

    #[test]
    #[should_panic(expected = "the option `x` of the `priority` select isn't a value of its column")]
    fn a_number_column_takes_number_options() {
        let _ = Select::<Post, _>::new(PRIORITY).options([("x", "X")]);
    }

    #[test]
    #[should_panic(expected = "the `status` select has two options with the value `draft`")]
    fn options_are_unique() {
        let _ = Select::<Post, _>::new(STATUS).options([("draft", "Draft"), ("draft", "Again")]);
    }

    #[test]
    fn options_add_up() {
        let select = Select::<Post, _>::new(STATUS)
            .options([(Status::Published, "Published")])
            .option_groups([("Unpublished", [(Status::Draft, "Draft")])]);
        assert!(errors(select, json!("draft")).is_empty());
        let select = Select::new(PRIORITY).options([(1, "Low")]).options([(2, "High")]);
        assert_eq!(
            schema(select)["options"],
            json!([{ "value": "1", "label": "Low" }, { "value": "2", "label": "High" }])
        );
    }

    #[test]
    #[should_panic(expected = "the `status` select has two options with the value `draft`")]
    fn a_value_is_one_option_across_calls() {
        let _ = status().options([(Status::Draft, "Again")]);
    }

    #[test]
    #[should_panic(expected = "the `published` select has options of another source, which fixed options can't join")]
    fn a_boolean_select_takes_no_fixed_options() {
        let _ = Select::<Post, _>::new(Post::PUBLISHED).boolean().options([(1, "Open")]);
    }

    #[test]
    #[should_panic(expected = "the `priority` select has two sources of options")]
    fn fixed_options_leave_no_room_for_another_source() {
        let _ = Select::new(PRIORITY)
            .options(Vec::<(i64, &str)>::new())
            .options_with(COUNTRY, |_: i64| async { Ok([(1, "Low")]) });
    }

    #[test]
    fn a_select_whose_options_are_empty_allows_no_value() {
        let none = || Select::new(STATUS).options(Vec::<(Status, &str)>::new());
        assert_eq!(Form::<Post>::new().components((none(),)).spec.check(&[]), Ok(()));
        assert!(errors(none(), Value::Null).is_empty());
        assert_eq!(errors(none(), json!("draft")).len(), 1);
    }

    #[test]
    fn a_select_without_a_source_of_options_fails_the_boot() {
        let form = Form::<Post>::new()
            .components((Select::<Post, _>::new(STATUS).descriptions([(Status::Draft, "Not live yet")]),));
        assert_eq!(
            form.spec.check(&[]),
            Err(SchemaError::NoOptions {
                field: ["status"],
                sources: SELECT_SOURCES,
            })
        );
        assert_eq!(search_form().spec.check(&[]), Ok(()));
    }

    #[test]
    fn a_default_is_a_value_of_the_column() {
        assert_eq!(schema(status().default(Status::Draft))["default"], json!("draft"));
        assert_eq!(schema(Select::new(PRIORITY).default(2))["default"], json!("2"));
        assert_eq!(schema(tags().default(["rust"]))["default"], json!(["rust"]));
        assert_eq!(schema(Select::new(PRIORITY))["nullable"], json!(true));
        assert!(schema(status()).get("nullable").is_none());
    }

    #[test]
    #[should_panic(expected = "the default of the `tags` select isn't a value of its column")]
    fn a_list_default_is_a_list() {
        let _ = tags().default("rust");
    }

    fn errors<V: 'static, R: 'static>(select: Select<Post, V, R>, value: Value) -> Vec<String> {
        let form = Form::<Post>::new().components((select,));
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
        assert!(errors(status(), json!("draft")).is_empty());
        assert_eq!(errors(status(), json!("archived")), ["The selected status is invalid."]);
        assert_eq!(errors(status(), json!(["draft"])), ["The selected status is invalid."]);
        assert_eq!(
            errors(status().required(), json!(null)),
            ["The status field is required."]
        );

        let priority = || Select::new(PRIORITY).options([(1, "Low"), (2, "High")]);
        assert!(errors(priority(), json!("2")).is_empty());
        assert!(errors(priority(), json!(1)).is_empty());
        assert!(errors(priority(), json!(null)).is_empty());
        assert_eq!(errors(priority(), json!(3)).len(), 1);
    }

    #[test]
    fn a_multiple_select_takes_a_list_of_options() {
        assert!(errors(tags(), json!(["rust", "go"])).is_empty());
        assert!(errors(tags(), json!([])).is_empty());
        assert_eq!(
            errors(tags(), json!(["rust", "java"])),
            ["The selected tags is invalid."]
        );
        assert_eq!(errors(tags(), json!("rust")).len(), 1);
        assert_eq!(errors(tags().required(), json!([])), ["The tags field is required."]);
    }

    #[test]
    fn option_groups_show_under_headings_and_are_options_too() {
        let city = || {
            Select::new(PRIORITY).options([(0, "Anywhere")]).option_groups([
                ("France", vec![(1, "Paris"), (2, "Lyon")]),
                ("Germany", vec![(3, "Berlin")]),
            ])
        };
        let schema = schema(city());
        assert_eq!(schema["options"], json!([{ "value": "0", "label": "Anywhere" }]));
        assert_eq!(
            schema["optionGroups"],
            json!([
                { "label": "France", "options": [{ "value": "1", "label": "Paris" }, { "value": "2", "label": "Lyon" }] },
                { "label": "Germany", "options": [{ "value": "3", "label": "Berlin" }] },
            ])
        );
        assert!(errors(city(), json!("0")).is_empty());
        assert!(errors(city(), json!(3)).is_empty());
        assert_eq!(errors(city(), json!(4)).len(), 1);
    }

    #[test]
    #[should_panic(expected = "the `priority` select has two options with the value `1`")]
    fn a_grouped_option_is_one_option() {
        let _ = Select::new(PRIORITY).option_groups([("A", vec![(1, "One")]), ("B", vec![(1, "Uno")])]);
    }

    #[test]
    fn disabled_options_show_but_cant_be_chosen() {
        let invalid = |field: &str| Err(vec![format!("The selected {field} is invalid.")]);
        let form = Form::<Post>::new().components((status().disabled_options_with(|value, offer| {
            value == "draft" && offer.user::<Reader>().is_some_and(|reader| !reader.editor)
        }),));
        assert_eq!(seen(&form, &WRITER)["disabledOptions"], json!(["draft"]));
        assert_eq!(save(&form, &WRITER, None, json!("published")), Ok(()));
        assert_eq!(save(&form, &WRITER, None, json!("draft")), invalid("status"));
        assert!(seen(&form, &EDITOR).get("disabledOptions").is_none());
        assert_eq!(save(&form, &EDITOR, None, json!("draft")), Ok(()));
        // Disabling before the options are set disables among them too.
        let form = Form::<Post>::new().components((Select::new(Post::TAGS)
            .disabled_options_with(|value, _| value == "go")
            .options([("rust", "Rust"), ("go", "Go")]),));
        assert_eq!(save(&form, &WRITER, None, json!(["rust", "go"])), invalid("tags"));
        // A boolean select disables `true` or `false`.
        let form = Form::<Post>::new().components((Select::new(Post::PUBLISHED)
            .boolean()
            .disabled_options_with(|value, _| value == "true"),));
        assert_eq!(seen(&form, &WRITER)["disabledOptions"], json!(["true"]));
        assert_eq!(save(&form, &WRITER, None, json!(false)), Ok(()));
        assert_eq!(save(&form, &WRITER, None, json!(true)), invalid("published"));
    }

    #[test]
    fn an_edit_keeps_the_choice_that_the_record_holds_and_no_other() {
        let form = Form::<Post>::new().components((Select::new(Post::TITLE)
            .options([("published", "Published"), ("draft", "Draft")])
            .disabled_options_with(|value, _| value == "draft"),));
        let holding = |value: Value| Map::from_iter([("title".to_owned(), value)]);
        let refused = || Err(vec!["The selected title is invalid.".to_owned()]);
        let (draft, gone) = (holding(json!("draft")), holding(json!("gone")));
        assert_eq!(save(&form, &WRITER, Some(&draft), json!("draft")), Ok(()));
        assert_eq!(save(&form, &WRITER, Some(&gone), json!("gone")), Ok(()));
        for (record, value) in [
            (None, "draft"),
            (None, "gone"),
            (Some(&gone), "draft"),
            (Some(&draft), "gone"),
            (Some(&holding(json!("published"))), "draft"),
        ] {
            assert_eq!(
                save(&form, &WRITER, record, json!(value)),
                refused(),
                "{record:?}: {value}"
            );
        }

        let form = Form::<Post>::new().components((Select::new(Post::TAGS)
            .options([("rust", "Rust"), ("php", "PHP"), ("go", "Go")])
            .disabled_options_with(|value, _| value != "rust"),));
        let record = Map::from_iter([("tags".to_owned(), json!(["php", "java"]))]);
        let edit = |tags: Value| save(&form, &WRITER, Some(&record), tags).is_ok();
        assert!(edit(json!(["php", "java", "rust"])) && edit(json!(["java"])) && edit(json!([])));
        assert!(!edit(json!(["php", "go"])) && !edit(json!(["python"])) && !edit(json!("php")));
    }

    #[test]
    fn a_code_that_the_select_offers_no_more_stays() {
        let form = Form::<Post>::new().components((Select::country(Post::TITLE).only(["VN"]),));
        let record = Map::from_iter([("title".to_owned(), json!("FR"))]);
        assert_eq!(save(&form, &WRITER, Some(&record), json!("FR")), Ok(()));
        assert!(save(&form, &WRITER, Some(&record), json!("DE")).is_err());
        assert!(save(&form, &WRITER, None, json!("FR")).is_err());
    }

    #[test]
    fn an_item_keeps_a_choice_that_an_item_of_its_list_holds() {
        let form = Form::<Post>::new().components((Repeater::has_many(Post::comments).schema(|item| {
            item.components((Select::new(Comment::PIN)
                .options([("a", "A"), ("b", "B"), ("c", "C")])
                .disabled_options_with(|value, _| value != "a"),))
        }),));
        let record = json!({ "comments": [{ "id": 3, "pin": "b" }, { "id": 7, "pin": "gone" }] });
        let record = record.as_object().unwrap();
        let edit = |pin: &str| {
            save(
                &form,
                &WRITER,
                Some(record),
                json!([{ "id": 3, "pin": pin }, { "id": 7, "pin": "gone" }]),
            )
        };
        assert_eq!((edit("b"), edit("a")), (Ok(()), Ok(())));
        assert!(edit("c").is_err(), "a disabled option that no item holds");
        assert!(save(&form, &WRITER, None, json!([{ "pin": "b" }])).is_err());
    }

    #[test]
    fn a_program_reads_only_the_options_that_its_user_may_choose() {
        let form = Form::<Post>::new().components((status().disabled_options_with(|value, offer| {
            value == "draft" && offer.user::<Reader>().is_some_and(|reader| !reader.editor)
        }),));
        let choices = |reader: &Reader| {
            let access = ready(form.spec.access(reader)).unwrap();
            let schema = form.spec.json_schema(Operation::Create, &access).to_value();
            schema["properties"]["status"]["oneOf"].as_array().map(Vec::len)
        };
        assert_eq!((choices(&WRITER), choices(&EDITOR)), (Some(1), Some(2)));
    }

    #[test]
    fn options_that_a_sibling_item_chose_are_disabled_and_distinct() {
        let select = status().distinct_sibling_options();
        assert!(select.spec.field.is_distinct());
        assert_eq!(schema(select)["distinctSiblingOptions"], json!(true));
        assert!(schema(status()).get("distinctSiblingOptions").is_none());
    }

    #[test]
    #[should_panic(expected = "the `city_id` select disables options, which `options_from` can't load")]
    fn dependent_options_cant_be_disabled() {
        let city = Column::<Option<i64>>("city_id", PhantomData);
        let country = Column::<Option<i64>>("country_id", PhantomData);
        let _ = Select::new(city)
            .disabled_options_with(|value, _| value == "1")
            .options_with(country, |_: i64| async { Ok([(1, "Paris")]) });
    }

    #[test]
    fn a_multiple_select_limits_its_items() {
        let select = || tags().min_items(1).max_items(2);
        let schema = schema(select());
        assert_eq!((&schema["minItems"], &schema["maxItems"]), (&json!(1), &json!(2)));
        assert!(errors(select(), json!(["rust", "go"])).is_empty());
        assert_eq!(errors(select(), json!([])).len(), 1);
        assert_eq!(errors(select(), json!(["rust", "go", "php"])).len(), 1);
    }

    #[test]
    fn a_select_of_codes_offers_the_standards_and_searches_them() {
        let zones = schema(Select::time_zone(Post::TITLE).preferred(["Asia/Ho_Chi_Minh"]));
        assert_eq!(
            (&zones["searchable"], &zones["optionsSource"]["preferred"]),
            (&json!(true), &json!(["Asia/Ho_Chi_Minh"]))
        );
        let offered = zones["optionsSource"]["codes"].as_array().unwrap();
        assert!(offered.contains(&json!("UTC")) && !offered.contains(&json!("Asia/Saigon")));

        let countries = schema(Select::country(Post::TITLE).only(["VN", "SG"]));
        assert_eq!(
            countries["optionsSource"],
            json!({ "kind": "country", "codes": ["VN", "SG"] })
        );
        assert!(countries.get("searchable").is_none() && countries.get("options").is_none());
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct CodeCase {
        name: String,
        kind: CodeKind,
        only: Option<Vec<String>>,
        #[serde(default)]
        preferred: Vec<String>,
        default: Option<String>,
        default_func: Option<String>,
        boots: Option<bool>,
        #[serde(default)]
        takes: Vec<String>,
        #[serde(default)]
        refuses: Vec<String>,
    }

    impl CodeCase {
        fn form(&self) -> Form<Post> {
            let mut select = match self.kind {
                CodeKind::TimeZone => Select::time_zone(Post::TITLE),
                CodeKind::Country => Select::country(Post::TITLE),
                CodeKind::Currency => Select::currency(Post::TITLE),
                CodeKind::Language => Select::language(Post::TITLE),
            };
            if let Some(only) = self.only.clone() {
                select = select.only(only);
            }
            if !self.preferred.is_empty() {
                select = select.preferred(self.preferred.clone());
            }
            if let Some(default) = self.default.clone() {
                select = select.default(default);
            }
            if let Some(default) = self.default_func.clone() {
                select = select.default_with(move |(): &()| std::future::ready(Ok(default.clone())));
            }
            Form::new().components((select,))
        }
    }

    // Every language's select of codes boots and takes what the shared cases say.
    #[test]
    fn a_select_of_codes_answers_the_shared_cases() {
        #[derive(Deserialize)]
        struct Vectors {
            cases: Vec<CodeCase>,
        }
        let vectors: Vectors =
            serde_json::from_str(include_str!("../../../../../conformance/vectors/code-cases.json")).unwrap();
        for case in vectors.cases {
            let form = case.form();
            let boots = form.spec.check(&[]);
            assert_eq!(
                boots.is_ok(),
                case.boots != Some(false),
                "{} boots: {boots:?}",
                case.name
            );
            if boots.is_err() {
                continue;
            }
            let access = ready(form.spec.access(&())).unwrap();
            let write = |operation, code: Option<&String>| {
                let input = code.map(|code| ("title".to_owned(), json!(code))).into_iter().collect();
                let wording = Wording::english();
                let (states, mut input) = form.spec.resolve(operation, input, None, &access, &[], &wording)?;
                let no_unique = |_| -> Rule { unreachable!("no field is unique") };
                ready(
                    form.spec
                        .validate_resolved(operation, &states, &mut input, &access, Rules::new(), no_unique),
                )
                .map(|()| input.remove("title"))
            };
            for operation in [Operation::Create, Operation::Edit] {
                for code in &case.takes {
                    assert_eq!(
                        write(operation, Some(code)).unwrap(),
                        Some(json!(code)),
                        "{}: {code}",
                        case.name
                    );
                }
                for code in &case.refuses {
                    let written = write(operation, Some(code));
                    // The column decodes no null, which an empty text is read as.
                    assert!(
                        !matches!(&written, Ok(Some(value)) if !value.is_null()),
                        "{} takes {code:?}: {written:?}",
                        case.name
                    );
                }
            }
            if let Some(code) = case.default.as_ref().or(case.default_func.as_ref()) {
                let written = write(Operation::Create, None);
                if case.refuses.contains(code) {
                    assert!(written.is_err(), "{} writes {written:?}", case.name);
                } else {
                    assert_eq!(written.unwrap(), Some(json!(code)), "{} is left out", case.name);
                }
            }
        }
    }

    #[test]
    fn a_select_of_several_codes_checks_each() {
        let languages = || Select::language(Post::TAGS).only(["vi", "pt-BR"]);
        assert!(errors(languages(), json!(["pt-BR", "vi"])).is_empty());
        assert_eq!(
            errors(languages(), json!(["vi", "en"])),
            ["The selected tags is invalid."]
        );
    }

    #[test]
    fn a_write_takes_no_codes_as_null_where_its_column_does() {
        fn takes<V: FormValue>(select: Select<Post, V, Codes>) -> [bool; 3] {
            let schema = select.only(["vi", "en"]).spec.field.json_schema().to_value();
            [json!(null), json!([]), json!(["vi"])].map(|value| jsonschema::is_valid(&schema, &value))
        }
        let nullable = Column::<Option<Json<Vec<String>>>>("spoken", PhantomData);
        assert_eq!(takes(Select::language(Post::TAGS)), [false, true, true]);
        assert_eq!(takes(Select::language(nullable)), [true, true, true]);
    }

    #[test]
    fn a_select_names_codes_that_its_standard_has_and_that_it_offers() {
        let problem = |select: Select<Post, String, Codes>| {
            let form = Form::<Post>::new().components((select,));
            form.spec.check(&[]).unwrap_err().to_string()
        };
        assert_eq!(
            problem(Select::country(Post::TITLE).only(["vn"])),
            "`title` offers `vn`, which isn't an ISO 3166-1 country code"
        );
        assert_eq!(
            problem(Select::country(Post::TITLE).only(["VN"]).preferred(["SG"])),
            "`title` gives a place at the top to `SG`, which none of its options holds: add the option, or drop the value"
        );
    }

    #[test]
    fn a_select_shows_a_code_that_is_named_twice_once() {
        let select = Select::country(Post::TITLE)
            .only(["VN", "SG", "VN"])
            .preferred(["SG", "SG"]);
        let source = select.spec.codes.unwrap().to_schema();
        assert_eq!(source.codes, ["VN", "SG"]);
        assert_eq!(source.preferred, ["SG"]);
    }

    #[test]
    fn a_choice_starts_with_one_of_its_options() {
        let problem = |component: Form<Post>| component.spec.check(&[]).map_err(|error| error.to_string());
        let refused = |field: &str, value: &str| {
            Err(format!(
                "`{field}` starts with `{value}`, which is none of the options that it can choose: add the option, or \
                 start with another"
            ))
        };
        let form = Form::<Post>::new;
        assert_eq!(
            problem(form().components((Select::country(Post::TITLE).only(["VN"]).default("DE"),))),
            refused("title", "DE")
        );
        let priority = || Select::new(PRIORITY).options([(1, "Low"), (2, "High")]);
        assert_eq!(problem(form().components((priority().default(2),))), Ok(()));
        assert_eq!(
            problem(form().components((priority().default(3),))),
            refused("priority", "3")
        );
        let tags = || Select::new(Post::TAGS).options([("rust", "Rust"), ("go", "Go")]);
        assert_eq!(problem(form().components((tags().default(["go"]),))), Ok(()));
        assert_eq!(
            problem(form().components((tags().default(["go", "php"]),))),
            refused("tags", "php")
        );
        let radio = Radio::new(Post::TITLE).options([("a", "A")]).default("b");
        assert_eq!(problem(form().components((radio,))), refused("title", "b"));
    }

    #[test]
    fn a_boolean_select_chooses_true_or_false() {
        let open = || Select::new(Post::PUBLISHED).boolean();
        let schema = schema(open().default(true));
        assert_eq!((&schema["boolean"], &schema["default"]), (&json!(true), &json!(true)));
        assert!(schema.get("options").is_none());
        assert!(errors(open(), json!(true)).is_empty());
        assert!(errors(open(), json!(false)).is_empty());
        assert_eq!(errors(open(), json!("maybe")).len(), 1);
    }

    /// A plan of the shelf.
    #[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum Plan {
        Calendar,
        Draft,
    }

    impl HasLabel for Plan {
        fn label(&self) -> Label {
            match self {
                Self::Calendar => "Calendar".into(),
                Self::Draft => "Draft".into(),
            }
        }
    }

    impl HasOptions for Plan {
        const VALUES: &'static [Self] = &[Self::Calendar, Self::Draft];
    }

    #[laravel::test(app = application)]
    fn option_labels_and_headings_read_in_the_requests_locale(_app: laravel::Application) {
        let plan = Column::<Plan>("plan", PhantomData);
        let select = Select::<Post, _>::new(plan).enum_options();
        let grouped = Select::<Post, _>::new(plan).option_groups([("Calendar", Plan::options())]);
        let group = |select: &Select<Post, Plan>| {
            serde_json::to_value(select.spec.to_schema()).unwrap()["optionGroups"][0]["label"].clone()
        };
        assert_eq!(group(&grouped), json!("Calendar"));
        let options =
            |select: &Select<Post, Plan>| serde_json::to_value(select.spec.to_schema()).unwrap()["options"].clone();
        assert_eq!(
            options(&select),
            json!([{ "value": "calendar", "label": "Calendar" }, { "value": "draft", "label": "Draft" }])
        );
        let titles = |select: &Select<Post, Plan>| {
            let schema = select.spec.field.json_schema().to_value();
            schema["oneOf"]
                .as_array()
                .unwrap()
                .iter()
                .map(|choice| choice["title"].clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(titles(&select), [json!("Calendar"), json!("Draft")]);
        crate::i18n::set_locale("vi");
        assert_eq!(
            options(&select),
            json!([{ "value": "calendar", "label": "Lịch" }, { "value": "draft", "label": "Draft" }]),
            "the translated label reads in each request's locale, the other as written"
        );
        assert_eq!(
            group(&grouped),
            json!("Lịch"),
            "a group's heading reads as its options do"
        );
        assert_eq!(
            titles(&select),
            [json!("Lịch"), json!("Draft")],
            "a client that writes without the panel reads the choices in its locale too"
        );
    }

    #[test]
    fn enum_options_are_the_types_values_with_their_labels() {
        let stage = Column::<Stage>("stage", PhantomData);
        let options = json!([
            { "value": "draft", "label": "Draft" },
            { "value": "in_review", "label": "In review" },
            { "value": "published", "label": "Published" },
        ]);
        assert_eq!(schema(Select::new(stage).enum_options())["options"], options);
        assert!(errors(Select::new(stage).enum_options(), json!("in_review")).is_empty());
        assert_eq!(errors(Select::new(stage).enum_options(), json!("archived")).len(), 1);

        let stages = Column::<Json<Vec<Stage>>>("stages", PhantomData);
        assert_eq!(schema(Select::new(stages).enum_options())["options"], options);
        let list: CheckboxList<Post, _> = CheckboxList::new(stages).enum_options();
        let list = serde_json::to_value(Box::new(list).into_spec().to_schema()).unwrap();
        assert_eq!(list["options"], options);
        let maybe = Column::<Option<Stage>>("stage", PhantomData);
        let radio: Radio<Post, _> = Radio::new(maybe).enum_options();
        let radio = serde_json::to_value(Box::new(radio).into_spec().to_schema()).unwrap();
        assert_eq!(radio["options"], options);
    }

    const COUNTRY: Column<Option<i64>> = Column("country_id", PhantomData);
    const CITY: Column<Option<i64>> = Column("city_id", PhantomData);

    fn city() -> Select<Post, Option<i64>> {
        Select::new(CITY).options_with(COUNTRY, |country: i64| async move {
            let cities = match country {
                1 => vec![(10, "Paris"), (11, "Lyon")],
                2 => vec![(20, "Berlin")],
                _ => Vec::new(),
            };
            Ok(cities)
        })
    }

    fn options(form: &Form<Post>, field: &str, parent: Value) -> Option<Vec<(String, String)>> {
        let access = FieldAccess::default();
        let (select, _) = located(form.fields(), &access, field, Operation::Create, &Field::loads_options)?;
        let options = ready(select.options_from()?.options(parent)).unwrap();
        Some(options.into_iter().map(|option| (option.value, option.label)).collect())
    }

    #[test]
    fn dependent_options_are_those_of_the_parents_value() {
        let form = Form::<Post>::new().components((city(),));
        let berlin = Some(vec![("20".into(), "Berlin".into())]);
        assert_eq!(options(&form, "city_id", json!(2)), berlin);
        // The endpoint passes the value as the query string's text.
        assert_eq!(options(&form, "city_id", json!("2")), berlin);
        assert_eq!(options(&form, "city_id", json!(1)).unwrap().len(), 2);
        assert_eq!(options(&form, "city_id", Value::Null), Some(Vec::new()));
        assert_eq!(options(&form, "city_id", json!("x")), Some(Vec::new()));
        assert_eq!(options(&form, "country_id", json!(1)), None);

        let schema = schema(city());
        assert_eq!(schema["optionsFrom"], "country_id");
        assert!(schema.get("options").is_none());
        assert!(self::schema(status()).get("optionsFrom").is_none());
    }

    #[test]
    fn a_parent_decodes_as_its_column() {
        assert_eq!(parent_value::<bool>(json!("true")), Some(true));
        assert_eq!(parent_value::<Option<i32>>(json!("7")), Some(7));
        assert_eq!(parent_value::<String>(json!("42")), Some("42".to_owned()));
        assert_eq!(parent_value::<Option<String>>(json!("")), None);
        assert_eq!(parent_value::<Option<String>>(Value::Null), None);
    }

    fn dependent_errors(input: Value, record: Option<Value>) -> Vec<String> {
        let form = Form::<Post>::new().components((city(),));
        let (Value::Object(input), record) = (
            input,
            record.map(|record| match record {
                Value::Object(record) => record,
                _ => unreachable!(),
            }),
        ) else {
            unreachable!()
        };
        let operation = if record.is_some() {
            Operation::Edit
        } else {
            Operation::Create
        };
        let keys = ItemKeys::default();
        match ready(
            form.spec
                .check_dependent_options(operation, &input, &keys, record.as_ref()),
        ) {
            Ok(()) => Vec::new(),
            Err(error) => error
                .downcast_ref::<InvalidInput>()
                .expect("an error bag")
                .errors()
                .values()
                .flatten()
                .cloned()
                .collect(),
        }
    }

    #[test]
    fn a_dependent_choice_must_be_an_option_of_the_parent() {
        assert!(dependent_errors(json!({ "country_id": 1, "city_id": "11" }), None).is_empty());
        assert!(dependent_errors(json!({ "country_id": "2", "city_id": 20 }), None).is_empty());
        assert!(dependent_errors(json!({ "country_id": 1, "city_id": null }), None).is_empty());
        assert_eq!(
            dependent_errors(json!({ "country_id": 1, "city_id": "20" }), None),
            ["The selected city id is invalid."]
        );
        assert_eq!(
            dependent_errors(json!({ "city_id": "20" }), None),
            ["The selected city id is invalid."]
        );

        // An edit reads the parent from the record when the input leaves it out.
        let record = || Some(json!({ "country_id": 2, "city_id": 20 }));
        assert!(dependent_errors(json!({ "city_id": "20" }), record()).is_empty());
        assert_eq!(dependent_errors(json!({ "city_id": "10" }), record()).len(), 1);
        assert_eq!(
            dependent_errors(json!({ "country_id": 1, "city_id": "20" }), record()).len(),
            1
        );
        // It may keep a choice that the parent no longer offers, as long as it keeps the parent too.
        let moved = || Some(json!({ "country_id": 3, "city_id": 20 }));
        assert!(dependent_errors(json!({ "country_id": 3, "city_id": "20" }), moved()).is_empty());
        assert_eq!(
            dependent_errors(json!({ "country_id": 2, "city_id": "21" }), moved()).len(),
            1
        );
        // A choice that the input leaves out is kept, so it must fit a parent that the input changes.
        assert!(dependent_errors(json!({ "country_id": 2 }), record()).is_empty());
        assert!(dependent_errors(json!({ "country_id": 3 }), moved()).is_empty());
        assert_eq!(
            dependent_errors(json!({ "country_id": 1 }), record()),
            ["The selected city id is invalid."]
        );
        assert!(
            dependent_errors(
                json!({ "country_id": 1 }),
                Some(json!({ "country_id": 2, "city_id": null }))
            )
            .is_empty()
        );
    }

    #[test]
    fn a_dependent_choice_of_a_related_record_reads_the_parent_that_its_item_may_not_change() {
        let form = Form::<Post>::new().components((Repeater::has_many(Post::comments).schema(|item| {
            item.components((
                TextInput::new(Comment::VOTES).editable_for(|_: &()| false),
                Select::new(Comment::PIN).options_with(Comment::VOTES, |votes: i32| async move {
                    Ok(match votes {
                        1 => vec![("a", "A"), ("b", "B")],
                        _ => vec![("c", "C")],
                    })
                }),
            ))
        }),));
        let object = |value: Value| match value {
            Value::Object(values) => values,
            _ => unreachable!(),
        };
        let record = object(json!({ "comments": [
            { "id": 3, "votes": 2, "pin": "c" },
            { "id": 7, "votes": 1, "pin": "a" },
            { "id": 8, "votes": 1, "pin": "gone" },
        ] }));
        let save = |item: Value| {
            let saved = ready(FormInput::validate(
                &form.spec,
                Operation::Edit,
                &(),
                Write::unversioned(WriteKind::Form, object(json!({ "comments": [item] }))),
                Some(&record),
                Rules::new(),
                &[],
                |_| -> Rule { unreachable!("no field is unique") },
            ));
            saved.map(|_| ()).map_err(|error| {
                let invalid = error.downcast_ref::<InvalidInput>().expect("an error bag");
                invalid.errors().keys().cloned().collect::<Vec<_>>()
            })
        };
        let refused = Err(vec!["comments.0.pin".to_owned()]);
        assert_eq!(save(json!({ "id": 7, "pin": "a" })), Ok(()));
        assert_eq!(save(json!({ "id": 7, "pin": "b" })), Ok(()));
        assert_eq!(save(json!({ "id": 8, "pin": "gone" })), Ok(()), "a kept choice");
        assert_eq!(
            save(json!({ "id": 7, "votes": 2, "pin": "c" })),
            refused,
            "a forged parent"
        );
        assert_eq!(save(json!({ "pin": "b" })), refused, "an item of no record");
    }

    #[test]
    fn the_options_of_an_item_are_those_of_the_form_around_it() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::VIEWS),
            Repeater::has_many(Post::comments).schema(|item| {
                item.components((
                    TextInput::new(Comment::VOTES),
                    Select::new(Comment::PIN).options_with(
                        (outer_field(Post::VIEWS), Comment::VOTES),
                        |(views, votes): (i32, i32)| async move { Ok([(format!("{views}-{votes}"), "Pin")]) },
                    ),
                ))
            }),
        ));
        assert_eq!(form.spec.check(&[]), Ok(()));
        let schema = serde_json::to_value(form.spec.components[1].to_schema()).unwrap();
        assert_eq!(schema["children"][1]["optionsFrom"], json!(["../views", "votes"]));
        let single = Select::<Comment, _>::new(Comment::PIN)
            .options_with(outer_field(Post::VIEWS), |_: i32| async { Ok([("a", "A")]) });
        assert_eq!(
            serde_json::to_value(single.spec.to_schema()).unwrap()["optionsFrom"],
            json!("../views")
        );

        let object = |value: Value| match value {
            Value::Object(values) => values,
            _ => unreachable!(),
        };
        let stored = object(json!({ "views": 1, "comments": [
            { "id": 7, "votes": 2, "pin": "1-2" },
            { "id": 8, "votes": 3, "pin": "gone" },
        ] }));
        let save = |input: Value, record: Option<&Map<String, Value>>| {
            let operation = if record.is_some() {
                Operation::Edit
            } else {
                Operation::Create
            };
            let keys = ItemKeys::default();
            let input = object(input);
            match ready(form.spec.check_dependent_options(operation, &input, &keys, record)) {
                Ok(()) => Vec::new(),
                Err(error) => {
                    let invalid = error.downcast_ref::<InvalidInput>().expect("an error bag");
                    invalid.errors().keys().cloned().collect::<Vec<_>>()
                }
            }
        };
        let none = Vec::<String>::new();
        let items = |pin: &str| json!([{ "votes": 2, "pin": pin }]);
        assert_eq!(save(json!({ "views": 5, "comments": items("5-2") }), None), none);
        assert_eq!(
            save(json!({ "views": 6, "comments": items("5-2") }), None),
            ["comments.0.pin"]
        );
        assert_eq!(save(json!({ "comments": items("5-2") }), None), ["comments.0.pin"]);
        assert_eq!(
            save(json!({ "comments": items("1-2") }), Some(&stored)),
            none,
            "the record's"
        );
        assert_eq!(
            save(json!({ "comments": [{ "votes": 3, "pin": "gone" }] }), Some(&stored)),
            none,
            "a kept choice"
        );
        assert_eq!(
            save(
                json!({ "views": 4, "comments": [{ "votes": 3, "pin": "gone" }] }),
                Some(&stored)
            ),
            ["comments.0.pin"],
            "a kept choice under a changed field of the form"
        );
        assert_eq!(
            save(json!({ "views": 4 }), Some(&stored)),
            ["comments.0.pin", "comments.1.pin"],
            "the items that the write leaves out"
        );
        assert_eq!(save(json!({ "title": "Hello" }), Some(&stored)), none);
    }

    #[test]
    fn a_multiple_dependent_select_chooses_among_the_options() {
        let list = Column::<Json<Vec<String>>>("cities", PhantomData);
        let form = Form::<Post>::new().components((Select::new(list)
            .options_with(Post::TITLE, |title: String| async move {
                Ok([("a", "A"), ("b", "B")].into_iter().filter(move |_| title == "ab"))
            }),));
        let check = |input: Value| {
            let Value::Object(input) = input else { unreachable!() };
            let keys = ItemKeys::default();
            ready(
                form.spec
                    .check_dependent_options(Operation::Create, &input, &keys, None),
            )
            .is_ok()
        };
        assert!(check(json!({ "title": "ab", "cities": ["a", "b"] })));
        assert!(check(json!({ "title": "cd", "cities": [] })));
        assert!(!check(json!({ "title": "ab", "cities": ["a", "c"] })));
        assert!(!check(json!({ "title": "cd", "cities": ["a"] })));
    }

    #[test]
    fn a_choice_that_shows_every_option_is_checked_as_a_selects() {
        let tags = || Column::<Json<Vec<String>>>("tags", PhantomData);
        let options =
            |title: String| async move { Ok([("a", "A"), ("b", "B")].into_iter().filter(move |_| title == "ab")) };
        let forms = [
            Form::<Post>::new().components((CheckboxList::new(tags()).options_with(Post::TITLE, options),)),
            Form::<Post>::new().components((ToggleButtons::new(tags()).multiple().options_with(Post::TITLE, options),)),
            Form::<Post>::new().components((Radio::new(ROOM).options_with(Post::TITLE, options),)),
        ];
        for (form, (field, several)) in forms.iter().zip([("tags", true), ("tags", true), ("room", false)]) {
            let chosen = |value: &str| if several { json!([value]) } else { json!(value) };
            let check = |title: &str, value: &str| {
                let input = Map::from_iter([("title".to_owned(), json!(title)), (field.to_owned(), chosen(value))]);
                let keys = ItemKeys::default();
                ready(
                    form.spec
                        .check_dependent_options(Operation::Create, &input, &keys, None),
                )
                .is_ok()
            };
            assert!(check("ab", "a"), "{field}");
            assert!(!check("ab", "c"), "{field}");
            assert!(!check("cd", "a"), "{field}");
            assert_eq!(
                self::options(form, field, json!("ab")).map(|options| options.len()),
                Some(2)
            );
        }
    }

    const FLOOR: Column<i32> = Column("floor", PhantomData);
    const ROOM: Column<Option<String>> = Column("room", PhantomData);

    fn room() -> Select<Post, Option<String>> {
        Select::new(ROOM).options_with((CITY, FLOOR), |(city, floor): (i64, i32)| async move {
            Ok((floor > 0).then(|| (format!("{city}-{floor}"), format!("Room {floor}"))))
        })
    }

    #[test]
    fn options_from_several_parents_are_those_of_every_value() {
        let form = Form::<Post>::new().components((room(),));
        let room = Some(vec![("10-2".into(), "Room 2".into())]);
        assert_eq!(options(&form, "room", json!(["10", "2"])), room);
        assert_eq!(options(&form, "room", json!([10, 2])), room);
        assert_eq!(options(&form, "room", json!(["10", "0"])), Some(Vec::new()));
        assert_eq!(
            options(&form, "room", json!(["10", null])),
            Some(Vec::new()),
            "a parent without a value"
        );
        assert_eq!(
            options(&form, "room", json!(["10"])),
            Some(Vec::new()),
            "too few parents"
        );
        assert_eq!(options(&form, "room", json!(["10", "2", "3"])), Some(Vec::new()));
        assert_eq!(options(&form, "room", json!("10")), Some(Vec::new()), "a single value");

        assert_eq!(schema(self::room())["optionsFrom"], json!(["city_id", "floor"]));

        let form = Form::<Post>::new().components((self::room(),));
        let check = |input: Value, record: Option<Value>| {
            let (Value::Object(input), record) = (
                input,
                record.map(|record| match record {
                    Value::Object(record) => record,
                    _ => unreachable!(),
                }),
            ) else {
                unreachable!()
            };
            let operation = if record.is_some() {
                Operation::Edit
            } else {
                Operation::Create
            };
            let keys = ItemKeys::default();
            ready(
                form.spec
                    .check_dependent_options(operation, &input, &keys, record.as_ref()),
            )
            .is_ok()
        };
        assert!(check(json!({ "city_id": 10, "floor": 2, "room": "10-2" }), None));
        assert!(
            !check(json!({ "city_id": 11, "floor": 2, "room": "10-2" }), None),
            "another city"
        );
        assert!(
            !check(json!({ "city_id": 10, "floor": 3, "room": "10-2" }), None),
            "another floor"
        );
        assert!(!check(json!({ "floor": 2, "room": "10-2" }), None), "a parent left out");
        let record = || Some(json!({ "city_id": 10, "floor": 2, "room": "10-2" }));
        assert!(check(json!({ "floor": 2 }), record()));
        assert!(
            !check(json!({ "floor": 3 }), record()),
            "a kept room under a changed floor"
        );
        let moved = || Some(json!({ "city_id": 10, "floor": 0, "room": "10-2" }));
        assert!(
            check(json!({ "room": "10-2" }), moved()),
            "an edit that keeps the room and every parent"
        );
        assert!(!check(
            json!({ "city_id": 10, "room": "10-2" }),
            Some(json!({ "city_id": 11, "floor": 0, "room": "10-2" }))
        ));
    }

    #[test]
    #[should_panic(expected = "the options of the `room` select can't depend on the select itself")]
    fn several_parents_dont_include_the_select() {
        let _ = Select::<Post, _>::new(ROOM).options_with((CITY, ROOM), |_| async { Ok([("a", "A")]) });
    }

    #[test]
    #[should_panic(expected = "the `city_id` select has options of another source, which fixed options can't join")]
    fn dependent_options_take_no_fixed_ones() {
        let _ = city().options([(10, "Paris")]);
    }

    #[test]
    #[should_panic(expected = "the options of the `city_id` select can't depend on the select itself")]
    fn dependent_options_depend_on_another_field() {
        let _ = Select::<Post, _>::new(CITY).options_with(CITY, |_| async { Ok([(1, "One")]) });
    }

    #[test]
    fn options_carry_their_descriptions_and_icons() {
        let select = status()
            .descriptions([(Status::Draft, "Only the staff can read it.")])
            .icons([(Status::Published, Icon::Globe)]);
        assert_eq!(
            schema(select)["options"],
            json!([
                { "value": "published", "label": "Published", "icon": "globe" },
                { "value": "draft", "label": "Draft", "description": "Only the staff can read it." },
            ])
        );
    }

    #[test]
    fn details_before_the_options_reach_them() {
        let select = Select::<Post, _>::new(STATUS)
            .icons([(Status::Published, Icon::Globe)])
            .options([(Status::Published, "Published"), (Status::Draft, "Draft")]);
        assert_eq!(schema(select)["options"][0]["icon"], "globe");
    }

    #[test]
    fn an_icon_is_for_an_option() {
        let form = Form::<Post>::new().components((Select::<Post, _>::new(STATUS)
            .options([(Status::Published, "Published")])
            .icons([(Status::Draft, Icon::Globe)]),));
        let error = form.spec.check(&[]).unwrap_err();
        assert_eq!(
            error.to_string(),
            "`status` gives an icon to `draft`, which none of its options holds: add the option, or drop the value"
        );
    }

    #[test]
    fn the_presentation_props_reach_the_schema() {
        let select = tags()
            .search_debounce(Duration::from_millis(750))
            .empty_message("No tags yet.")
            .without_selectable_placeholder()
            .position(SelectPosition::Top)
            .prefix("#")
            .suffix_icon(Icon::Tag)
            .reorderable();
        let schema = schema(select);
        assert_eq!(schema["searchDebounce"], 750);
        assert_eq!(schema["emptyMessage"], "No tags yet.");
        assert_eq!(schema["withoutSelectablePlaceholder"], true);
        assert_eq!(schema["position"], "top");
        assert_eq!(schema["prefix"], "#");
        assert_eq!(schema["suffixIcon"], "tag");
        assert_eq!(schema["reorderable"], true);
        assert!(
            schema.get("createOptionForm").is_none() && schema.get("tableSelect").is_none(),
            "a select's modals show only to whom they are granted"
        );
    }

    const COUNTRIES: [&str; 4] = ["France", "Germany", "Vietnam", "Singapore"];
    const SHIPPING: Column<Option<String>> = Column("shipping_country", PhantomData);
    const VISITED: Column<Json<Vec<String>>> = Column("visited", PhantomData);

    fn countries(search: String) -> impl Future<Output = laravel::Result<Vec<(&'static str, &'static str)>>> {
        let search = search.to_lowercase();
        let found = COUNTRIES
            .into_iter()
            .filter(|country| country.to_lowercase().contains(&search))
            .map(|country| (country, country))
            .collect();
        async move { Ok(found) }
    }

    fn country_label(country: String) -> impl Future<Output = laravel::Result<Option<String>>> {
        let known = COUNTRIES.contains(&country.as_str());
        async move { Ok(known.then(|| country.to_uppercase())) }
    }

    fn search_form() -> Form<Post> {
        Form::new().components((
            Select::new(SHIPPING)
                .search_results_with(countries)
                .option_label_with(country_label),
            Select::new(VISITED)
                .search_results_with(countries)
                .option_label_with(country_label)
                .multiple(),
        ))
    }

    fn search_errors(input: Value, record: Option<Value>) -> Vec<String> {
        let (Value::Object(input), record) = (input, record.and_then(|record| record.as_object().cloned())) else {
            unreachable!()
        };
        let operation = if record.is_some() {
            Operation::Edit
        } else {
            Operation::Create
        };
        match ready(
            search_form()
                .spec
                .check_search_results(operation, &input, record.as_ref()),
        ) {
            Ok(()) => Vec::new(),
            Err(error) => error
                .downcast_ref::<InvalidInput>()
                .expect("an error bag")
                .errors()
                .keys()
                .cloned()
                .collect(),
        }
    }

    #[test]
    fn a_search_results_select_finds_its_options_on_the_server() {
        let form = search_form();
        let select = Select::new(SHIPPING)
            .search_results_with(countries)
            .option_label_with(country_label);
        let schema = serde_json::to_value(select.spec.to_schema()).unwrap();
        assert_eq!(schema["searchResults"], true);
        assert_eq!(schema["searchable"], true);
        assert!(schema.get("options").is_none());
        let field = form.fields().next().unwrap();
        let found = ready(search_results(field, "an")).unwrap().unwrap();
        let labels: Vec<_> = found.iter().map(|option| option.label.as_str()).collect();
        assert_eq!(labels, ["France", "Germany"]);
        assert!(
            ready(search_results(form.fields().nth(1).unwrap(), "x"))
                .unwrap()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn the_edit_page_labels_the_chosen_values() {
        let form = search_form();
        let mut fields = form.fields();
        let (single, list) = (fields.next().unwrap(), fields.next().unwrap());
        assert_eq!(
            ready(search_result_labels(single, &json!("Vietnam"))).unwrap(),
            Some(json!("VIETNAM"))
        );
        assert_eq!(ready(search_result_labels(single, &json!("Atlantis"))).unwrap(), None);
        assert_eq!(
            ready(search_result_labels(list, &json!(["Singapore", "Atlantis", "France"]))).unwrap(),
            Some(json!([
                { "value": "Singapore", "label": "SINGAPORE" },
                { "value": "France", "label": "FRANCE" },
            ]))
        );
    }

    #[test]
    fn a_write_chooses_only_values_that_the_select_labels() {
        assert!(search_errors(json!({ "shipping_country": "France", "visited": ["Vietnam"] }), None).is_empty());
        assert!(search_errors(json!({ "shipping_country": null, "visited": [] }), None).is_empty());
        assert_eq!(
            search_errors(json!({ "shipping_country": "Atlantis" }), None),
            ["shipping_country"]
        );
        assert_eq!(
            search_errors(json!({ "visited": ["France", "Atlantis"] }), None),
            ["visited"]
        );
        // An edit keeps a value that the record holds, which the select may no longer offer.
        let record = json!({ "shipping_country": "Prussia" });
        assert!(search_errors(json!({ "shipping_country": "Prussia" }), Some(record.clone())).is_empty());
        assert_eq!(
            search_errors(json!({ "shipping_country": "Atlantis" }), Some(record)),
            ["shipping_country"]
        );
    }

    #[test]
    fn a_search_results_select_without_labels_fails_the_boot() {
        let form = Form::<Post>::new().components((Select::new(SHIPPING).search_results_with(countries),));
        assert_eq!(
            form.spec.check(&[]),
            Err(crate::form::SchemaError::UnlabelledSearchResults(["shipping_country"]))
        );
    }
}
