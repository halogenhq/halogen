use std::any::{TypeId, type_name};
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use schemars::Schema;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::form::json_schema::{self, array_of, one_of};
use crate::form::{FormValue, OPTIONS_LIMIT, relation_name};
use crate::i18n::{KeyLabels, Label};
use crate::model_column::{HasQuery, HasRelation, Marker, ModelColumn, Searchable};
use crate::options::{EnumColumn, enum_options};
use crate::resource::engine::viewer::ErasedUser;
use crate::resource::{BoxFuture, RecordOptions};
use crate::schema::{self, SelectOption};
use crate::table::callback::{Argument, KeysClosure, QueryClosure};
use crate::table::{Constraint, Filter, FilterSpec, FilterValue, TableFilter, filter};

/// The value of the choice that [`empty_option`](SelectFilter::empty_option) adds, which
/// keeps the records without a value, as Filament names it.
pub const EMPTY_OPTION: &str = "__empty";

type SearchFn = dyn Fn(String) -> BoxFuture<'static, Vec<SelectOption>> + Send + Sync;
type LabelsFn = dyn Fn(Vec<String>) -> BoxFuture<'static, Vec<SelectOption>> + Send + Sync;

/// Filters on a column equal to the chosen value. It takes the columns that a form's `Select` can
/// write, of type `V`, and decodes the query-string value as the column's type, so that
/// `filter[views]=3` compares `views` with the number 3. A [`relationship`](Self::relationship)
/// filter keeps the records that a relation relates to the chosen record of the related model `R`
/// instead, and a [`query`](Self::query) filter, of [`ByQuery`], those that its own query keeps for
/// the chosen values.
///
/// ```ignore
/// SelectFilter::new(Post::status).enum_options().multiple()
/// SelectFilter::relationship(Post::user, User::name).label("Author").searchable()
/// ```
pub struct SelectFilter<M, V = (), R = ()> {
    spec: SelectFilterSpec,
    model: Marker<(M, V, R)>,
}

/// What a [`SelectFilter::query`] filters by: no column, but the query that its
/// [`query_with`](SelectFilter::query_with) makes of the chosen values.
#[derive(Debug)]
pub struct ByQuery;

struct SelectFilterSpec {
    filter: Filter,
    schema: schema::SelectFilter,
    placeholder: Option<Label>,
    empty_option_label: Option<Label>,
    decode: fn(&str) -> Option<Value>,
    value_json_schema: fn() -> Schema,
    options: Vec<String>,
    option_labels: KeyLabels<String>,
    relationship: Option<RecordOptions>,
    loader: Option<OptionsLoader>,
    search: Option<Arc<SearchFn>>,
    labels: Option<Arc<LabelsFn>>,
    keys: Option<KeysClosure>,
}

type LoadOptions = dyn Fn(ErasedUser<'_>) -> Option<BoxFuture<'static, Vec<SelectOption>>> + Send + Sync;

// What `options_with` gives a user of the type `user`.
struct OptionsLoader {
    user: TypeId,
    user_type: &'static str,
    load: Arc<LoadOptions>,
}

impl<M, V, R> std::fmt::Debug for SelectFilter<M, V, R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SelectFilter").finish_non_exhaustive()
    }
}

impl<M> SelectFilter<M> {
    /// A filter of options on `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> SelectFilter<M, C::Value>
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
        <C::Value as FormValue>::Input: Serialize,
    {
        SelectFilter::with_filter(
            Filter::new(column.name()),
            decode::<C::Value>,
            <C::Value as FormValue>::json_schema,
        )
    }

    /// A select over the records that `relation`, a relation such as `Post::user`, relates, each
    /// labelled by `title`, the related model's text column, as in
    /// `SelectFilter::relationship(Post::user, User::name)`. The filter is named after the relation,
    /// as in `filter[user]=3`, and keeps the records whose relation relates the record of that key.
    /// Write both as paths: `#[halogen::resource]` reads the relation's name and the related model
    /// from them.
    ///
    /// The list page offers the related records, ordered by `title`, to the users whom the related
    /// model's resource in the panel lets `view_any`, from that resource's query scope. To anyone
    /// else, and when the panel has no such resource, it offers none. The page carries at most
    /// [`OPTIONS_LIMIT`] of them: a filter of more related records searches them as the user types,
    /// starting with the first ones, as a [`searchable`](SelectFilter::searchable) one that
    /// [`preload`](SelectFilter::preload)s them does. A searchable one that doesn't preload them
    /// loads none with the page. [`query_with`](SelectFilter::query_with) narrows the related
    /// records, and [`option_label_with`](SelectFilter::option_label_with) labels them.
    pub fn relationship<R, Q, T>(_relation: R, title: T) -> SelectFilter<M, (), <M as HasRelation<R>>::Related>
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        T: ModelColumn<<M as HasRelation<R>>::Related>,
        T::Value: Searchable,
    {
        let name = relation_name::<R>();
        let mut select = SelectFilter::with_filter(
            Filter::new(name),
            |key| Some(Value::String(key.to_owned())),
            || json_schema::schema(json!({ "type": ["string", "integer"] })),
        );
        select.spec.relationship =
            Some(RecordOptions::new(title.name(), OPTIONS_LIMIT).of_model::<<M as HasRelation<R>>::Related>());
        select.spec.schema.relationship = Some(schema::SelectFilterRelationship {
            name: name.into(),
            title_attribute: title.name().into(),
        });
        select
    }

    /// A filter of options on no column, which reads `filter[name]` and keeps the records that its
    /// [`query_with`](SelectFilter::query_with) keeps for the chosen values, as
    /// [`TernaryFilter::query`](crate::table::TernaryFilter::query) does for a yes or a no. Its options
    /// are fixed with [`options`](SelectFilter::options), or found on the server as the user types with
    /// [`search_results_with`](SelectFilter::search_results_with):
    ///
    /// ```ignore
    /// SelectFilter::query("time_zone")
    ///     .multiple()
    ///     .search_results_with(time_zones_matching)
    ///     .option_labels_with(time_zone_labels)
    ///     .query_with(|query, _user: &User, zones: &[String]| query.filter(User::timezone.is_in(zones.to_vec())))
    /// ```
    ///
    /// The panel refuses at boot a filter of a query without `query_with`, or without options.
    pub fn query(name: &'static str) -> SelectFilter<M, ByQuery> {
        SelectFilter::with_filter(
            Filter::query(name),
            |value| Some(Value::String(value.to_owned())),
            || json_schema::schema(json!({ "type": "string" })),
        )
    }
}

impl<M: HasQuery> SelectFilter<M, ByQuery> {
    /// Keeps the records that `query` keeps of the model's query for the panel's user and the chosen
    /// values: those that the filter offers, in the order they were chosen, one for a filter that
    /// isn't [`multiple`](Self::multiple). A value that it doesn't offer, as one that
    /// [`option_labels_with`](Self::option_labels_with) doesn't label, never reaches `query`, and the
    /// list ignores a filter that keeps none.
    pub fn query_with<U, F>(mut self, query: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(M::Query, &U, &[String]) -> M::Query + Send + Sync + 'static,
    {
        self.spec.filter.set_closure(QueryClosure::new(
            move |builder: M::Query, user: &U, argument: &Argument| match argument {
                Argument::Value(value) => query(builder, user, value.values()),
                _ => builder,
            },
        ));
        self
    }
}

impl<M> SelectFilter<M, ByQuery> {
    // Keeps the records whose key the query of `keys` selects for the chosen values, in place of a `query_with`.
    pub(crate) fn keys_query(mut self, keys: KeysClosure) -> Self {
        self.spec.keys = Some(keys);
        self
    }

    /// Finds the options on the server as the user types: `search` takes the search text, empty
    /// before the user types, and returns the options that match it as `(value, label)` pairs, as
    /// [`options`](Self::options) takes them, such as the first 50 time zones whose name holds it. The
    /// page asks the table's filter-options endpoint for them.
    ///
    /// The filter labels its chosen values with
    /// [`option_labels_with`](Self::option_labels_with), which the list needs for its chips and to
    /// keep the values that it offers, so the panel fails to boot without it.
    ///
    /// # Panics
    ///
    /// When the options are already set, so that the panel fails to boot.
    #[track_caller]
    pub fn search_results_with<F, Fut, I, O, L>(mut self, search: F) -> Self
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<I>> + Send + 'static,
        I: IntoIterator<Item = (O, L)>,
        O: Serialize,
        L: Into<String>,
    {
        let name = self.spec.filter.name();
        assert!(
            self.spec.options.is_empty() && self.spec.loader.is_none(),
            "the `{name}` filter has two sources of options: keep one, such as `options` or `search_results_with`"
        );
        self.spec.search = Some(Arc::new(move |text: String| {
            let found = search(text);
            Box::pin(async move { found_options(name, found.await?) })
        }));
        self.spec.schema.search_results = true;
        self
    }

    /// Labels the chosen values of a filter whose options
    /// [`search_results_with`](Self::search_results_with) finds: `labels` takes the values, as the
    /// query string holds them, and returns the option of each that the filter offers as
    /// `(value, label)` pairs, leaving out any other, as in
    /// `option_labels_with(|zones: Vec<String>| async move { Ok(zones.into_iter().filter(is_zone).map(..)) })`.
    ///
    /// The list labels its chips with it, and filters by the values that it labels alone.
    pub fn option_labels_with<F, Fut, I, O, L>(mut self, labels: F) -> Self
    where
        F: Fn(Vec<String>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<I>> + Send + 'static,
        I: IntoIterator<Item = (O, L)>,
        O: Serialize,
        L: Into<String>,
    {
        let name = self.spec.filter.name();
        self.spec.labels = Some(Arc::new(move |values: Vec<String>| {
            let found = labels(values);
            Box::pin(async move { found_options(name, found.await?) })
        }));
        self
    }
}

// What a closure of the application's gives as options, each value as the query string holds it.
fn found_options<O: Serialize, L: Into<String>>(
    name: &str,
    found: impl IntoIterator<Item = (O, L)>,
) -> laravel::Result<Vec<SelectOption>> {
    found
        .into_iter()
        .map(|(value, label)| {
            let value = serde_json::to_value(value)
                .ok()
                .as_ref()
                .and_then(option_text)
                .ok_or_else(|| {
                    laravel::abort_with(
                        500,
                        format!("an option of the `{name}` filter must serialize to text or a number"),
                    )
                })?;
            Ok(SelectOption::new(value, label))
        })
        .collect()
}

impl<M, V: EnumColumn, R> SelectFilter<M, V, R> {
    /// Sets the choices of a column whose type implements [`HasOptions`](crate::HasOptions), such as
    /// an enum, or an `Option` of one: each of its values, labelled by its
    /// [`HasLabel`](crate::HasLabel), in their order.
    pub fn enum_options(self) -> Self {
        self.options(enum_options::<V>())
    }
}

impl<M, R: HasQuery> SelectFilter<M, (), R> {
    /// Narrows the related records that a relationship filter offers with `scope`, which takes the
    /// query of the related model's records, as in
    /// `scope(|query| query.filter(User::role.eq(Role::Author)))`. The options keep to the related
    /// model's resource's query scope too. A key of a record outside them matches no record.
    /// Beside [`query_with`](Self::query_with), both apply, in the order of the calls.
    pub fn scope<F>(mut self, scope: F) -> Self
    where
        F: Fn(R::Query) -> R::Query + Send + Sync + 'static,
    {
        if let Some(options) = &mut self.spec.relationship {
            options.set_scope(scope);
        }
        self
    }

    /// Narrows the related records for the panel's user, as [`scope`](Self::scope) does for everyone,
    /// as in `query_with(|query, user: &User| query.filter(User::team_id.eq(user.team_id)))`.
    /// Beside [`scope`](Self::scope), both apply, in the order of the calls.
    pub fn query_with<U, F>(mut self, modify: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(R::Query, &U) -> R::Query + Send + Sync + 'static,
    {
        if let Some(options) = &mut self.spec.relationship {
            options.set_modify_query(modify);
        }
        self
    }

    /// Labels each related record with what `label` gives it, as in
    /// `option_label_with(|user: &User| format!("{} ({})", user.name, user.email))`, in place of its
    /// title. The search still looks in the title column, which orders the records too.
    pub fn option_label_with<L: Into<String>>(mut self, label: impl Fn(&R) -> L + Send + Sync + 'static) -> Self {
        if let Some(options) = &mut self.spec.relationship {
            options.set_option_label(move |record: &R| label(record).into());
        }
        self
    }
}

impl<M, V, R> SelectFilter<M, V, R> {
    fn with_filter(filter: Filter, decode: fn(&str) -> Option<Value>, value_json_schema: fn() -> Schema) -> Self {
        Self {
            spec: SelectFilterSpec {
                filter,
                schema: schema::SelectFilter::default(),
                placeholder: None,
                empty_option_label: None,
                decode,
                value_json_schema,
                options: Vec::new(),
                option_labels: KeyLabels::default(),
                relationship: None,
                loader: None,
                search: None,
                labels: None,
                keys: None,
            },
            model: PhantomData,
        }
    }

    /// Sets the choices, as `(value, label)` pairs in the order they are shown, each value one of
    /// the column's, such as `[(Stage::Draft, "Draft")]` or `[(1, "Low"), (2, "High")]`. A label reads in the request's locale. Only these values filter the
    /// table then; any other value is ignored.
    ///
    /// # Panics
    ///
    /// When a value isn't text or a number, or isn't one of the column's, or when
    /// [`search_results_with`](SelectFilter::search_results_with) finds the options, so that the panel
    /// fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<Label>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        let name = self.spec.filter.name();
        assert!(
            self.spec.loader.is_none(),
            "the `{name}` filter has two sources of options: keep `options` or `options_with`"
        );
        assert!(
            self.spec.search.is_none(),
            "the `{name}` filter finds its options with `search_results_with`"
        );
        let mut labels = Map::new();
        self.spec.options.clear();
        self.spec.option_labels = KeyLabels::default();
        for (value, label) in options {
            let value = serde_json::to_value(value)
                .ok()
                .as_ref()
                .and_then(option_text)
                .unwrap_or_else(|| panic!("an option of the `{name}` filter must serialize to text or a number"));
            assert!(
                (self.spec.decode)(&value).is_some(),
                "the option `{value}` of the `{name}` filter isn't a value of its column"
            );
            let label = self.spec.option_labels.add(value.clone(), label.into());
            labels.insert(value.clone(), Value::String(label));
            self.spec.options.push(value);
        }
        self.spec.schema.options = Some(labels);
        self
    }

    /// Sets the choices that `options` gives the list's user, as `(value, label)` pairs in the order
    /// they are shown, each value one of the column's: what the server reads as each visit of the
    /// list asks, such as the distinct values that a plugin's table holds, as in
    /// `options_with(|_user: User| async move { Ok(vec![("photos", "Photos")]) })`. The list page
    /// loads them after the records, as a relationship filter's related records, so the resource's
    /// schema, which every user with the same answer shares, holds none. A value outside them filters
    /// the list as any value of the column does, within what the list shows the user.
    ///
    /// # Panics
    ///
    /// When the filter has its options or is a [`relationship`](Self::relationship) filter, so that
    /// the panel fails to boot.
    #[track_caller]
    pub fn options_with<U, F, Fut, I, O, L>(mut self, options: F) -> Self
    where
        U: Clone + Send + Sync + 'static,
        F: Fn(U) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<I>> + Send + 'static,
        I: IntoIterator<Item = (O, L)>,
        O: Serialize,
        L: Into<String>,
    {
        let name = self.spec.filter.name();
        assert!(
            self.spec.relationship.is_none(),
            "the `{name}` filter offers the related records, which `options_with` can't replace"
        );
        assert!(
            self.spec.options.is_empty() && self.spec.search.is_none(),
            "the `{name}` filter has two sources of options: keep one, such as `options` or `options_with`"
        );
        let load = move |user: ErasedUser<'_>| -> Option<BoxFuture<'static, Vec<SelectOption>>> {
            let found = options(user.downcast_ref::<U>()?.clone());
            Some(Box::pin(async move {
                found
                    .await?
                    .into_iter()
                    .map(|(value, label)| {
                        let value = serde_json::to_value(value).ok().as_ref().and_then(option_text);
                        let value = value.ok_or_else(|| {
                            laravel::abort_with(
                                500,
                                format!("an option of the `{name}` filter must serialize to text or a number"),
                            )
                        })?;
                        Ok(SelectOption::new(value, label))
                    })
                    .collect()
            }))
        };
        self.spec.loader = Some(OptionsLoader {
            user: TypeId::of::<U>(),
            user_type: type_name::<U>(),
            load: Arc::new(load),
        });
        self
    }

    /// Sets the label of the choice that doesn't filter. The renderer says "All" without one.
    pub fn placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.spec.placeholder = Some(placeholder.into());
        self
    }

    /// Lets the user choose several values, sent as a repeated `filter[name][]`, and keeps the
    /// records equal to any of them.
    ///
    /// # Panics
    ///
    /// Panics if the filter offers an [empty option](Self::empty_option).
    #[track_caller]
    pub fn multiple(mut self) -> Self {
        assert!(
            !self.spec.schema.empty_option,
            "a select filter with an empty option can't be `multiple`"
        );
        self.spec.schema.multiple = true;
        self
    }

    /// Lets the user search the choices. A [`relationship`](Self::relationship) filter searches the
    /// related records on the server as the user types, and loads none with the page unless it
    /// [`preload`](Self::preload)s them.
    pub fn searchable(mut self) -> Self {
        self.spec.schema.searchable = true;
        self
    }

    // The options come from the filter's own endpoint, which the caller answers.
    pub(crate) fn searches_server(mut self) -> Self {
        self.spec.schema.search_results = true;
        self
    }

    /// Loads a searchable relationship filter's first related records with the page, as one that
    /// isn't searchable does, so that its first choices show before any search.
    pub fn preload(mut self) -> Self {
        self.spec.schema.preload = true;
        self
    }

    /// Adds a choice that keeps the records without a value, such as the posts without an author.
    /// The renderer labels it "None" unless [`empty_option_label`](Self::empty_option_label) says
    /// otherwise.
    ///
    /// # Panics
    ///
    /// When the filter is [`multiple`](Self::multiple), or is a [`query`](SelectFilter::query)
    /// filter, whose `query_with` decides what each value keeps.
    #[track_caller]
    pub fn empty_option(mut self) -> Self {
        assert!(
            !self.spec.schema.multiple,
            "a `multiple` select filter can't have an empty option"
        );
        assert!(
            !self.spec.filter.is_query(),
            "the `{}` select filter of a query has no empty option: its `query_with` decides what each value keeps",
            self.spec.filter.name()
        );
        self.spec.schema.empty_option = true;
        self
    }

    /// Sets the label of the choice that [`empty_option`](Self::empty_option) adds.
    pub fn empty_option_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.empty_option_label = Some(label.into());
        self
    }

    /// Filters the list by `value` while its query string sets none of the table's filters, as when
    /// the list first opens. A list sets a [`multiple`](Self::multiple) filter's choices.
    ///
    /// # Panics
    ///
    /// When `value` isn't text, a number, a boolean, or a list of them.
    #[track_caller]
    pub fn default<D: Serialize>(mut self, value: D) -> Self {
        let text = |value: &Value| {
            option_text(value).unwrap_or_else(|| panic!("a select filter's default can't be `{value}`"))
        };
        let value = match serde_json::to_value(value) {
            Ok(Value::Array(values)) => schema::FilterDefault::Many(values.iter().map(text).collect()),
            Ok(value) => schema::FilterDefault::One(text(&value)),
            Err(error) => panic!("a select filter's default must serialize to JSON: {error}"),
        };
        self.spec.schema.default = Some(value);
        self
    }
}

/// A JSON value as an option's value or label: text as it is, and numbers and booleans as they
/// print. Anything else, such as `null`, has no text.
pub fn option_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(_) | Value::Bool(_) => Some(value.to_string()),
        _ => None,
    }
}

pub(crate) fn decode<T>(value: &str) -> Option<Value>
where
    T: FormValue,
    T::Input: Serialize,
{
    let input = T::decode(Value::String(value.to_owned()))?;
    serde_json::to_value(input).ok()
}

filter!(SelectFilter<M, V, R>);

impl FilterSpec for SelectFilterSpec {
    fn to_schema(&self) -> schema::Filter {
        let mut schema = schema::SelectFilter {
            filter: self.filter.base(),
            placeholder: self.placeholder.as_ref().map(Label::text),
            empty_option_label: self.empty_option_label.as_ref().map(Label::text),
            ..self.schema.clone()
        };
        if let Some(options) = &mut schema.options {
            self.option_labels.relabel_map(options);
        }
        schema.into()
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    /// One value keeps the records equal to it, and a list those equal to one of its values. The
    /// values that aren't options, or don't decode as the column's type, are ignored. The empty
    /// option keeps the records without a value. A relationship filter keeps the records whose
    /// relation relates the record of one of the keys, or with the empty option, relates none. A
    /// filter of a query keeps those that its closure keeps for the values that are options.
    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        if self.filter.is_query() {
            let is_option = |value: &&String| self.options.is_empty() || self.options.contains(value);
            let values: Vec<String> = value.values().iter().filter(is_option).cloned().collect();
            if values.is_empty() {
                return None;
            }
            if let Some(keys) = &self.keys {
                return Some(Constraint::Keys(keys.bind(self.filter.name(), values)));
            }
            return self.filter.queried(Argument::Value(FilterValue::Many(values)));
        }
        let column = self.filter.column()?;
        let is_relationship = self.relationship.is_some();
        if self.schema.empty_option && value.as_str() == Some(EMPTY_OPTION) {
            return Some(if is_relationship {
                Constraint::Unrelated(column)
            } else {
                Constraint::IsNull(column)
            });
        }
        let decode = |value: &String| {
            let is_option = self.options.is_empty() || self.options.contains(value);
            is_option.then(|| (self.decode)(value)).flatten()
        };
        let values: Vec<Value> = value.values().iter().filter_map(decode).collect();
        match (value, is_relationship) {
            (_, true) => (!values.is_empty()).then_some(Constraint::Related(column, values)),
            (FilterValue::One(_), false) => Some(Constraint::Equals(column, values.into_iter().next()?)),
            (FilterValue::Many(_), false) => (!values.is_empty()).then_some(Constraint::In(column, values)),
            (FilterValue::Fields(_), false) => None,
        }
    }

    fn reads(&self, value: &FilterValue) -> bool {
        match value {
            FilterValue::Many(values) => {
                let reads = |value: &String| self.constraint(&FilterValue::Many(vec![value.clone()])).is_some();
                !values.is_empty() && values.iter().all(reads)
            }
            value => self.constraint(value).is_some(),
        }
    }

    fn record_options(&self) -> Option<&RecordOptions> {
        self.relationship.as_ref()
    }

    fn load_options(&self, user: ErasedUser<'_>) -> Option<BoxFuture<'static, Vec<SelectOption>>> {
        (self.loader.as_ref()?.load)(user)
    }

    fn options_user(&self) -> Option<(TypeId, &'static str)> {
        self.loader.as_ref().map(|loader| (loader.user, loader.user_type))
    }

    fn problems(&self, owner: &str) -> Vec<String> {
        let name = self.filter.name();
        let mut problems = Vec::new();
        match (&self.search, &self.labels) {
            (Some(_), None) => problems.push(format!(
                "{owner}'s `{name}` filter finds its options with `search_results_with` and labels none of the \
                 chosen ones: add `option_labels_with`"
            )),
            (None, Some(_)) => problems.push(format!(
                "{owner}'s `{name}` filter labels with `option_labels_with` the options that it finds as the user \
                 types: add `search_results_with`, or drop `option_labels_with` and give it its `options`"
            )),
            _ => {}
        }
        if self.filter.is_query() && self.options.is_empty() && self.search.is_none() {
            problems.push(format!(
                "{owner}'s `{name}` filter offers no option: give it its `options`, or find them with \
                 `search_results_with`"
            ));
        }
        let is_column = !self.filter.is_query() && self.relationship.is_none();
        if is_column && self.options.is_empty() && self.loader.is_none() && self.search.is_none() {
            problems.push(format!(
                "{owner}'s `{name}` filter offers no option: give it its `options`, or load them with `options_with`"
            ));
        }
        problems
    }

    fn search_results(&self, search: String) -> Option<BoxFuture<'static, Vec<SelectOption>>> {
        self.search.as_ref().map(|found| found(search))
    }

    fn option_labels(&self, values: Vec<String>) -> Option<BoxFuture<'static, Vec<SelectOption>>> {
        self.search.as_ref()?;
        self.labels.as_ref().map(|labels| labels(values))
    }

    /// One of the options, each the column's value that it filters by, titled by its label, or with
    /// none, a value of the column or a related record's key; a list of them for a
    /// [`multiple`](SelectFilter::multiple) filter. The empty option is
    /// [`EMPTY_OPTION`].
    fn json_schema(&self) -> Schema {
        let labels = self.schema.options.as_ref();
        let mut choices: Vec<(Value, String)> = self
            .options
            .iter()
            .filter_map(|option| {
                let label = labels.and_then(|labels| labels.get(option)).and_then(Value::as_str);
                Some(((self.decode)(option)?, label.unwrap_or_default().to_owned()))
            })
            .collect();
        let empty = self
            .empty_option_label
            .as_ref()
            .map_or_else(|| "None".to_owned(), Label::text);
        let value = match (choices.is_empty(), self.schema.empty_option) {
            (true, false) => (self.value_json_schema)(),
            (true, true) => json_schema::schema(json!({
                "anyOf": [(self.value_json_schema)(), { "const": EMPTY_OPTION, "title": empty }],
            })),
            (false, empty_option) => {
                if empty_option {
                    choices.push((EMPTY_OPTION.into(), empty));
                }
                one_of(choices)
            }
        };
        if self.schema.multiple { array_of(value) } else { value }
    }
}

impl<M: 'static, V: 'static, R: 'static> TableFilter<M> for SelectFilter<M, V, R> {
    fn into_spec(self: Box<Self>) -> Box<dyn FilterSpec> {
        Box::new(self.spec)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::ErasedRecord;
    use crate::model_column::fixtures::{Post, User};
    use crate::options::fixtures::Status;

    #[test]
    fn static_options_are_props_and_the_only_values() {
        let filter = SelectFilter::<Post>::new(Post::TITLE)
            .label("Title")
            .placeholder("Any title")
            .options([("hello", "Hello"), ("world", "World")]);
        assert_eq!(
            serde_json::to_value(filter.spec.to_schema()).unwrap(),
            json!({
                "component": "SelectFilter",
                "name": "title",
                "label": "Title",
                "placeholder": "Any title",
                "options": { "hello": "Hello", "world": "World" },
            })
        );
        assert_eq!(
            filter.spec.constraint(&"world".into()),
            Some(Constraint::Equals("title", json!("world")))
        );
        assert_eq!(filter.spec.constraint(&"other".into()), None);
    }

    #[derive(Clone)]
    struct Editor {
        desk: &'static str,
    }

    fn by_desk() -> SelectFilter<Post, String> {
        SelectFilter::<Post>::new(Post::TITLE)
            .options_with(|editor: Editor| async move { Ok(vec![(editor.desk, format!("The {} desk", editor.desk))]) })
    }

    #[tokio::test]
    async fn options_with_reads_each_users_options_outside_the_schema() {
        let filter = by_desk();
        let schema = serde_json::to_value(filter.spec.to_schema()).unwrap();
        assert!(
            schema.get("options").is_none(),
            "the schema, which other users share, holds none"
        );
        let options = |desk| {
            filter
                .spec
                .load_options(ErasedUser::new(&Editor { desk }))
                .expect("the editor's options")
        };
        assert_eq!(
            options("news").await.unwrap(),
            [SelectOption::new("news", "The news desk")]
        );
        assert_eq!(
            options("sport").await.unwrap(),
            [SelectOption::new("sport", "The sport desk")]
        );
        assert!(
            filter.spec.load_options(ErasedUser::new(&User)).is_none(),
            "a user of another type gets none"
        );
        assert_eq!(
            filter.spec.constraint(&"culture".into()),
            Some(Constraint::Equals("title", json!("culture"))),
            "any value of the column filters the list"
        );
    }

    #[tokio::test]
    async fn a_table_gives_the_filter_its_users_options() {
        let table = crate::table::TableSpec::from(crate::table::Table::<Post>::new().filters((by_desk(),)));
        assert!(table.loads_filter_options());
        let mut schema = table.to_schema();
        table
            .fill_loaded_options(&mut schema, ErasedUser::new(&Editor { desk: "news" }))
            .await
            .unwrap();
        assert_eq!(schema.filters[0].props["options"], json!({ "news": "The news desk" }));
        let problems = table.callback_problems::<User>("PostResource");
        assert!(
            problems.len() == 1 && problems[0].starts_with("PostResource's `title` filter's `options_with` takes a `"),
            "{problems:?}"
        );
    }

    #[test]
    #[should_panic(expected = "offers the related records, which `options_with` can't replace")]
    fn a_relationship_filter_keeps_its_related_records() {
        let _ = SelectFilter::<Post>::relationship(Post::user, User::NAME)
            .options_with(|_: Editor| async { Ok(Vec::<(String, String)>::new()) });
    }

    #[test]
    fn values_decode_as_the_column_type() {
        let filter = SelectFilter::<Post>::new(Post::ID).options([(1, "One"), (2, "Two")]);
        assert_eq!(
            serde_json::to_value(filter.spec.to_schema()).unwrap()["options"],
            json!({ "1": "One", "2": "Two" })
        );
        assert_eq!(
            filter.spec.constraint(&"2".into()),
            Some(Constraint::Equals("id", json!(2)))
        );
        assert_eq!(filter.spec.constraint(&"3".into()), None);

        let any = SelectFilter::<Post>::new(Post::ID);
        assert_eq!(
            any.spec.constraint(&"7".into()),
            Some(Constraint::Equals("id", json!(7)))
        );
        assert_eq!(any.spec.constraint(&"seven".into()), None);
    }

    #[test]
    fn a_list_keeps_the_records_equal_to_one_of_its_valid_values() {
        let filter = SelectFilter::<Post>::new(Post::ID).options([(1, "One"), (2, "Two"), (3, "Three")]);
        assert_eq!(
            filter.spec.constraint(&["1", "x", "3", "4"].into()),
            Some(Constraint::In("id", vec![json!(1), json!(3)]))
        );
        assert_eq!(filter.spec.constraint(&["4", "x"].into()), None);
        assert_eq!(filter.spec.constraint(&FilterValue::Many(Vec::new())), None);
    }

    #[test]
    fn a_nullable_column_filters_on_its_value() {
        let filter = SelectFilter::<Post>::new(Post::BODY);
        assert_eq!(
            filter.spec.constraint(&"x".into()),
            Some(Constraint::Equals("body", json!("x")))
        );
    }

    #[test]
    fn unsigned_and_decimal_values_decode_whole() {
        let shares = SelectFilter::<Post>::new(Post::SHARES);
        assert_eq!(
            shares.spec.constraint(&"18446744073709551615".into()),
            Some(Constraint::Equals("shares", json!(u64::MAX)))
        );
        assert_eq!(shares.spec.constraint(&"-1".into()), None);
        let price = SelectFilter::<Post>::new(Post::PRICE);
        assert_eq!(
            price.spec.constraint(&"0.1000000000000000055511151231257827".into()),
            Some(Constraint::Equals(
                "price",
                json!("0.1000000000000000055511151231257827")
            ))
        );
    }

    #[test]
    fn a_relationship_key_decodes_as_the_related_models_key() {
        use laravel::str::{Ulid, Uuid};

        let uuid = "67e55044-10b1-426f-9247-bb680e5fe0c8";
        assert_eq!(crate::resource::decode_key::<Uuid>(&json!(uuid)), uuid.parse().ok());
        let ulid = "01ARZ3NDEKTSV4RRFFQ69G5FAV";
        assert_eq!(crate::resource::decode_key::<Ulid>(&json!(ulid)), ulid.parse().ok());
        assert_eq!(
            crate::resource::decode_key::<u64>(&json!("18446744073709551615")),
            Some(u64::MAX)
        );
        assert_eq!(crate::resource::decode_key::<u64>(&json!(42)), Some(42));
        assert_eq!(crate::resource::decode_key::<Uuid>(&json!("4")), None);
    }

    #[test]
    fn option_text_is_text_numbers_and_booleans() {
        assert_eq!(option_text(&json!("Ann")).as_deref(), Some("Ann"));
        assert_eq!(option_text(&json!(42)).as_deref(), Some("42"));
        assert_eq!(option_text(&json!(true)).as_deref(), Some("true"));
        assert_eq!(option_text(&Value::Null), None);
    }

    #[test]
    fn a_relationship_is_named_after_its_relation_and_keeps_the_records_it_relates() {
        let filter = SelectFilter::relationship(Post::user, User::NAME);
        let schema = serde_json::to_value(filter.spec.to_schema()).unwrap();
        assert_eq!(schema["name"], json!("user"));
        assert_eq!(
            schema["relationship"],
            json!({ "name": "user", "titleAttribute": "name" })
        );
        assert!(schema.get("options").is_none());
        assert_eq!(
            filter.spec.constraint(&"4".into()),
            Some(Constraint::Related("user", vec![json!("4")]))
        );
        assert_eq!(
            filter.spec.constraint(&["4", "x"].into()),
            Some(Constraint::Related("user", vec![json!("4"), json!("x")]))
        );
        assert_eq!(filter.spec.constraint(&FilterValue::Many(Vec::new())), None);

        let author = SelectFilter::relationship(Post::user, User::NAME)
            .name("author")
            .empty_option();
        assert_eq!(
            serde_json::to_value(author.spec.to_schema()).unwrap()["name"],
            json!("author")
        );
        assert_eq!(
            author.spec.constraint(&EMPTY_OPTION.into()),
            Some(Constraint::Unrelated("user"))
        );
    }

    #[test]
    fn modifiers_are_props() {
        let filter = SelectFilter::relationship(Post::user, User::NAME)
            .multiple()
            .searchable()
            .preload()
            .default([3, 4]);
        let schema = serde_json::to_value(filter.spec.to_schema()).unwrap();
        assert_eq!(
            (
                &schema["multiple"],
                &schema["searchable"],
                &schema["preload"],
                &schema["default"]
            ),
            (&json!(true), &json!(true), &json!(true), &json!(["3", "4"]))
        );
        let one = SelectFilter::<Post>::new(Post::ID).default(7);
        assert_eq!(
            serde_json::to_value(one.spec.to_schema()).unwrap()["default"],
            json!("7")
        );
    }

    #[test]
    fn the_empty_option_keeps_the_records_without_a_value() {
        let filter = SelectFilter::<Post>::new(Post::BODY)
            .options([("x", "X")])
            .empty_option()
            .empty_option_label("No body");
        let schema = serde_json::to_value(filter.spec.to_schema()).unwrap();
        assert_eq!(
            (&schema["emptyOption"], &schema["emptyOptionLabel"]),
            (&json!(true), &json!("No body"))
        );
        assert_eq!(
            filter.spec.constraint(&EMPTY_OPTION.into()),
            Some(Constraint::IsNull("body"))
        );
        assert_eq!(
            filter.spec.constraint(&"x".into()),
            Some(Constraint::Equals("body", json!("x")))
        );
        let without = SelectFilter::<Post>::new(Post::BODY);
        assert_eq!(
            without.spec.constraint(&EMPTY_OPTION.into()),
            Some(Constraint::Equals("body", json!(EMPTY_OPTION)))
        );
    }

    #[test]
    #[should_panic(expected = "can't be `multiple`")]
    fn an_empty_option_and_several_values_dont_mix() {
        let _ = SelectFilter::<Post>::new(Post::BODY).empty_option().multiple();
    }

    struct Stage;

    impl ModelColumn<Post> for Stage {
        type Value = Status;

        fn name(&self) -> &'static str {
            "stage"
        }
    }

    #[test]
    fn an_enums_options_are_its_values_with_their_labels() {
        let filter = SelectFilter::new(Stage).enum_options().multiple();
        assert_eq!(
            serde_json::to_value(filter.spec.to_schema()).unwrap()["options"],
            json!({ "draft": "Draft", "in_review": "In review", "published": "Published" })
        );
        assert_eq!(
            filter.spec.constraint(&["in_review", "archived"].into()),
            Some(Constraint::In("stage", vec![json!("in_review")]))
        );
    }

    #[test]
    #[should_panic(expected = "the option `low` of the `views` filter isn't a value of its column")]
    fn an_option_is_a_value_of_its_column() {
        let _ = SelectFilter::<Post>::new(Post::VIEWS).options([("low", "Low")]);
    }

    fn zones() -> SelectFilter<Post, ByQuery> {
        SelectFilter::<Post>::query("time_zone")
            .multiple()
            .search_results_with(|search: String| async move {
                Ok(["Asia/Ho_Chi_Minh", "Europe/Berlin"]
                    .into_iter()
                    .filter(move |zone| zone.to_lowercase().contains(&search.to_lowercase()))
                    .map(|zone| (zone, zone.replace('_', " "))))
            })
            .option_labels_with(|zones: Vec<String>| async move {
                Ok(zones
                    .into_iter()
                    .filter(|zone| ["Asia/Ho_Chi_Minh", "Europe/Berlin"].contains(&zone.as_str()))
                    .map(|zone| (zone.clone(), zone.replace('_', " "))))
            })
            .query_with(|mut query, user: &String, zones: &[String]| {
                query.push(format!("{user} in {}", zones.join(", ")));
                query
            })
    }

    #[tokio::test]
    async fn a_filter_of_a_query_finds_its_options_and_keeps_what_its_closure_keeps() {
        let filter = zones();
        let schema = serde_json::to_value(filter.spec.to_schema()).unwrap();
        assert_eq!(
            schema,
            json!({
                "component": "SelectFilter",
                "name": "time_zone",
                "label": "Time zone",
                "multiple": true,
                "searchResults": true,
            })
        );
        assert!(filter.spec.problems("Staff").is_empty());
        let found = filter.spec.search_results("berl".to_owned()).unwrap().await.unwrap();
        assert_eq!(found, [SelectOption::new("Europe/Berlin", "Europe/Berlin")]);
        let labelled = filter
            .spec
            .option_labels(vec!["Asia/Ho_Chi_Minh".to_owned(), "Mars/Olympus".to_owned()])
            .unwrap()
            .await
            .unwrap();
        assert_eq!(labelled, [SelectOption::new("Asia/Ho_Chi_Minh", "Asia/Ho Chi Minh")]);
        let Some(Constraint::Query(callback)) = filter.spec.constraint(&["Asia/Ho_Chi_Minh", "Europe/Berlin"].into())
        else {
            panic!("the filter runs its closure");
        };
        assert_eq!(
            callback.queried(&"ann".to_owned()),
            ["ann in Asia/Ho_Chi_Minh, Europe/Berlin"]
        );
    }

    #[test]
    fn a_filter_of_a_query_keeps_to_its_fixed_options() {
        let filter = SelectFilter::<Post>::query("length")
            .options([("short", "Short"), ("long", "Long")])
            .query_with(|mut query, _: &String, lengths: &[String]| {
                query.extend(lengths.iter().cloned());
                query
            });
        let Some(Constraint::Query(callback)) = filter.spec.constraint(&["long", "epic"].into()) else {
            panic!("the filter runs its closure");
        };
        assert_eq!(callback.queried(&"ann".to_owned()), ["long"]);
        assert_eq!(filter.spec.constraint(&"epic".into()), None);
        assert!(filter.spec.search_results(String::new()).is_none());
        assert!(filter.spec.option_labels(vec!["long".to_owned()]).is_none());
    }

    #[test]
    fn a_filter_that_finds_its_options_labels_them_and_a_query_offers_some() {
        let unlabelled = SelectFilter::<Post>::query("time_zone")
            .search_results_with(|_: String| async { Ok([("UTC", "UTC")]) })
            .query_with(|query, _: &String, _: &[String]| query);
        assert_eq!(
            unlabelled.spec.problems("Staff"),
            [
                "Staff's `time_zone` filter finds its options with `search_results_with` and labels none of the chosen \
              ones: add `option_labels_with`"
            ]
        );
        let empty = SelectFilter::<Post>::query("time_zone").query_with(|query, _: &String, _: &[String]| query);
        assert_eq!(
            empty.spec.problems("Staff"),
            [
                "Staff's `time_zone` filter offers no option: give it its `options`, or find them with \
              `search_results_with`"
            ]
        );
    }

    #[test]
    fn a_columns_filter_offers_some_option_or_loads_them() {
        assert_eq!(
            SelectFilter::<Post>::new(Post::TITLE).spec.problems("Posts"),
            ["Posts's `title` filter offers no option: give it its `options`, or load them with `options_with`"]
        );
        let loaded =
            SelectFilter::<Post>::new(Post::TITLE).options_with(|(): ()| async { Ok(Vec::<(String, String)>::new()) });
        assert!(loaded.spec.problems("Posts").is_empty());
        let related = SelectFilter::<Post>::relationship(Post::user, User::NAME);
        assert!(related.spec.problems("Posts").is_empty());
    }

    #[test]
    #[should_panic(expected = "has no empty option")]
    fn a_filter_of_a_query_has_no_empty_option() {
        let _ = SelectFilter::<Post>::query("time_zone").empty_option();
    }

    #[test]
    #[should_panic(expected = "finds its options with `search_results_with`")]
    fn found_options_arent_fixed_too() {
        let _ = SelectFilter::<Post>::query("time_zone")
            .search_results_with(|_: String| async { Ok([("UTC", "UTC")]) })
            .options([("UTC", "UTC")]);
    }

    #[test]
    fn a_relationship_offers_the_related_records_that_its_query_keeps() {
        let plain = SelectFilter::relationship(Post::user, User::NAME);
        let options = plain
            .spec
            .record_options()
            .expect("a relationship filter offers records");
        assert_eq!((options.title(), options.limit()), ("name", OPTIONS_LIMIT));
        assert!(!options.modifies_query());

        let writers = SelectFilter::relationship(Post::user, User::NAME)
            .query_with(|mut query, user: &String| {
                query.push(format!("writers of {user}"));
                query
            })
            .option_label_with(|_: &User| "A writer");
        let options = writers
            .spec
            .record_options()
            .expect("a relationship filter offers records");
        assert!(options.modifies_query());
        assert_eq!(options.modified(&"ann".to_owned()).unwrap(), ["writers of ann"]);
        let ann = json!({ "id": 4, "name": "Ann" });
        let user = ErasedRecord::new("users", &User);
        assert_eq!(options.option(&user, &ann, "id").label, "A writer");
        assert!(SelectFilter::<Post>::new(Post::TITLE).spec.record_options().is_none());
    }
}
