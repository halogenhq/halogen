use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::callback::{Argument, KeysCallback, QueryCallback, QueryClosure};
use crate::i18n::Label;
use crate::resource::{AnyAbility, BoxAbility};
use crate::schema::{self, Responsive};

/// What every table filter shares: the `filter[name]` key it reads, the column it constrains, its
/// label, who sees it, and the closure that `query_with` gives it.
#[derive(Debug, Clone)]
pub struct Filter {
    name: &'static str,
    column: Option<&'static str>,
    query: bool,
    label: Option<Label>,
    always_visible: bool,
    promoted: bool,
    closure: Option<QueryClosure>,
    visible_for: Option<AnyAbility>,
}

impl Filter {
    pub(crate) fn new(column: &'static str) -> Self {
        Self {
            column: Some(column),
            ..Self::columns(column)
        }
    }

    pub(crate) fn query(name: &'static str) -> Self {
        Self {
            query: true,
            ..Self::columns(name)
        }
    }

    pub(crate) fn columns(name: &'static str) -> Self {
        Self {
            name,
            column: None,
            query: false,
            label: None,
            always_visible: false,
            promoted: false,
            closure: None,
            visible_for: None,
        }
    }

    /// Whether the filter keeps the records through its `scope` or `query_with` alone, as a
    /// [`QueryFilter`](super::QueryFilter), a [`TernaryFilter::query`](super::TernaryFilter::query),
    /// a [`DateFilter::query`](super::DateFilter::query) and a custom filter do.
    pub fn is_query(&self) -> bool {
        self.query
    }

    /// The key the filter reads from the query string, as in `filter[name]=value`.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The model column the filter constrains, or `None` for a filter that keeps the records
    /// through its own query, and a [`QueryBuilder`](super::QueryBuilder), whose rules constrain
    /// several.
    pub fn column(&self) -> Option<&'static str> {
        self.column
    }

    /// The filter's label, which defaults to what the panel's catalog calls its column, or else its name in sentence
    /// case.
    pub fn label(&self) -> String {
        self.label
            .as_ref()
            .map_or_else(|| Label::attribute(self.name).text(), Label::text)
    }

    /// Whether the filter shows whatever the user chose, which `always_visible` says.
    pub(crate) fn is_always_visible(&self) -> bool {
        self.always_visible
    }

    pub(crate) fn is_promoted(&self) -> bool {
        self.promoted
    }

    pub(crate) fn base(&self) -> schema::FilterBase {
        schema::FilterBase {
            name: self.name.into(),
            label: self.label(),
            always_on: self.always_visible,
            promoted: self.promoted,
        }
    }

    pub(crate) fn set_name(&mut self, name: &'static str) {
        self.name = name;
    }

    pub(crate) fn set_label(&mut self, label: Label) {
        self.label = Some(label);
    }

    pub(crate) fn set_always_visible(&mut self) {
        self.always_visible = true;
    }

    pub(crate) fn set_promoted(&mut self) {
        self.promoted = true;
    }

    pub(crate) fn set_visible_for(&mut self, ability: AnyAbility) {
        self.visible_for = Some(ability);
    }

    pub(crate) fn visible_for(&self) -> Option<&AnyAbility> {
        self.visible_for.as_ref()
    }

    pub(crate) fn visible_ability<U: 'static>(&self) -> Option<&BoxAbility<U>> {
        self.visible_for.as_ref()?.of::<U>()
    }

    pub(crate) async fn is_visible_for<U: Send + Sync + 'static>(&self, user: Option<&U>) -> laravel::Result<bool> {
        match &self.visible_for {
            Some(ability) => {
                let setter = || format!("the `visible_for` of the `{}` filter", self.name);
                ability.allows(user, setter).await
            }
            None => Ok(true),
        }
    }

    pub(crate) fn closure(&self) -> Option<&QueryClosure> {
        self.closure.as_ref()
    }

    pub(crate) fn set_closure(&mut self, closure: QueryClosure) {
        self.closure = Some(closure.after(self.closure.take()));
    }

    pub(crate) fn without_closure(self) -> Self {
        Self { closure: None, ..self }
    }

    pub(crate) fn queried(&self, argument: Argument) -> Option<Constraint> {
        let closure = self.closure.as_ref()?;
        Some(Constraint::Query(closure.bind(self.name, argument)))
    }
}

/// The most values that one filter takes from a repeated `filter[name][]`, or from all of its
/// `filter[name][..]` keys. The query string's further values are ignored, so that it can't expand
/// into an unbounded list.
pub const MAX_FILTER_VALUES: usize = 1000;

/// The most keys that a filter's value nests under its name, as `[0][or][1][0][value]` does in
/// `filter[builder][0][or][1][0][value]`. The query string's keys that nest deeper are ignored.
pub(crate) const MAX_FILTER_DEPTH: usize = 16;

/// A filter's value in the query string: `filter[name]=value` holds one, a repeated
/// `filter[name][]=value` a list, and `filter[name][key]=value` the values of the filter's fields by
/// key, as a custom filter's form and a query builder's rules send them. A field's value may be a
/// list or hold fields of its own, as in `filter[builder][0][value][]=draft`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum FilterValue {
    /// One value, from `filter[name]=value`.
    One(String),
    /// A list of values, from a repeated `filter[name][]=value`.
    Many(Vec<String>),
    /// The values of the filter's fields, by key, from `filter[name][key]=value`.
    Fields(BTreeMap<String, FilterValue>),
}

impl FilterValue {
    /// The value, unless it is a list or fields.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::One(value) => Some(value),
            Self::Many(_) | Self::Fields(_) => None,
        }
    }

    /// The values: the one value, or the list. Fields have none.
    pub fn values(&self) -> &[String] {
        match self {
            Self::One(value) => std::slice::from_ref(value),
            Self::Many(values) => values,
            Self::Fields(_) => &[],
        }
    }

    /// The fields' values by key, unless the value is one or a list.
    pub fn fields(&self) -> Option<&BTreeMap<String, FilterValue>> {
        match self {
            Self::Fields(fields) => Some(fields),
            Self::One(_) | Self::Many(_) => None,
        }
    }

    /// Whether the value turns a checkbox or a toggle on: `1` or `true`.
    pub fn is_on(&self) -> bool {
        matches!(self.as_str(), Some("1" | "true"))
    }

    /// The value that a client that lists the records without the panel's pages, such as an MCP
    /// client, sends as JSON, as the query string would carry it: text as it is, a number or a
    /// boolean as it prints, a list of them, or an object of fields, which may nest. `None` for
    /// `null`, and for a list that holds anything but text, numbers and booleans.
    pub fn from_json(value: &Value) -> Option<Self> {
        let text = |value: &Value| match value {
            Value::String(text) => Some(text.clone()),
            Value::Number(_) | Value::Bool(_) => Some(value.to_string()),
            _ => None,
        };
        match value {
            Value::Null => None,
            Value::Array(values) => values.iter().map(text).collect::<Option<_>>().map(Self::Many),
            Value::Object(fields) => Some(Self::Fields(
                fields
                    .iter()
                    .filter_map(|(key, value)| Some((key.clone(), Self::from_json(value)?)))
                    .collect(),
            )),
            value => text(value).map(Self::One),
        }
    }

    // Whether `from_json` keeps all of `value`, but the `null`s, which set nothing.
    pub(crate) fn holds_json(value: &Value) -> bool {
        match value {
            Value::Null => true,
            Value::Object(fields) => fields.values().all(Self::holds_json),
            value => Self::from_json(value).is_some(),
        }
    }

    /// The value as JSON: text, a list of text, or an object of the fields' values.
    pub fn to_json(&self) -> Value {
        match self {
            Self::One(value) => Value::String(value.clone()),
            Self::Many(values) => values.iter().cloned().map(Value::String).collect(),
            Self::Fields(fields) => Value::Object(
                fields
                    .iter()
                    .map(|(key, value)| (key.clone(), value.to_json()))
                    .collect(),
            ),
        }
    }

    /// The query string's pairs that set the value under `key`, such as `filter[status]`: one pair
    /// for one value, a `{key}[]` pair per value of a list, and a `{key}[field]` key per field.
    pub fn query_pairs(&self, key: &str) -> Vec<(String, String)> {
        match self {
            Self::One(value) => vec![(key.to_owned(), value.clone())],
            Self::Many(values) => values.iter().map(|value| (format!("{key}[]"), value.clone())).collect(),
            Self::Fields(fields) => fields
                .iter()
                .flat_map(|(field, value)| value.query_pairs(&format!("{key}[{field}]")))
                .collect(),
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::One(_) => 1,
            Self::Many(values) => values.len(),
            Self::Fields(fields) => fields.values().map(Self::len).sum(),
        }
    }
}

impl From<&str> for FilterValue {
    fn from(value: &str) -> Self {
        Self::One(value.to_owned())
    }
}

impl<const N: usize> From<[&str; N]> for FilterValue {
    fn from(values: [&str; N]) -> Self {
        Self::Many(values.map(str::to_owned).to_vec())
    }
}

impl<const N: usize> From<[(&str, FilterValue); N]> for FilterValue {
    fn from(fields: [(&str, FilterValue); N]) -> Self {
        Self::Fields(fields.map(|(key, value)| (key.to_owned(), value)).into())
    }
}

// A key whose brackets don't close, that nests past `MAX_FILTER_DEPTH`, or that gives more than `MAX_FILTER_VALUES`
// values, is ignored. Tells whether `filters` took the value.
pub(crate) fn read_filter_key(filters: &mut BTreeMap<String, FilterValue>, brackets: &str, value: &str) -> bool {
    let mut keys = Vec::new();
    let mut rest = brackets;
    while let Some(inner) = rest.strip_prefix('[') {
        let Some((key, after)) = inner.split_once(']') else {
            return false;
        };
        keys.push(key);
        rest = after;
    }
    let (Some((&name, path)), "") = (keys.split_first(), rest) else {
        return false;
    };
    if name.is_empty() || path.len() > MAX_FILTER_DEPTH {
        return false;
    }
    if filters
        .get(name)
        .is_some_and(|filter| filter.len() >= MAX_FILTER_VALUES)
    {
        return false;
    }
    let mut slot = filters
        .entry(name.to_owned())
        .or_insert_with(|| FilterValue::Many(Vec::new()));
    for (index, key) in path.iter().enumerate() {
        if index + 1 == path.len() && (key.is_empty() || key.parse::<u32>().is_ok()) {
            match slot {
                FilterValue::Many(values) => values.push(value.to_owned()),
                other => *other = FilterValue::Many(vec![value.to_owned()]),
            }
            return true;
        }
        if !matches!(slot, FilterValue::Fields(_)) {
            *slot = FilterValue::Fields(BTreeMap::new());
        }
        let FilterValue::Fields(fields) = slot else {
            unreachable!("the value was just made fields");
        };
        slot = fields
            .entry((*key).to_owned())
            .or_insert_with(|| FilterValue::Many(Vec::new()));
    }
    *slot = FilterValue::One(value.to_owned());
    true
}

/// What a filter's value or a tab asks of the list query, which the code that `#[halogen::resource]`
/// generates in the host crate turns into a condition on the model's query.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Constraint {
    /// The column is null.
    IsNull(&'static str),
    /// The column isn't null.
    IsNotNull(&'static str),
    /// The column equals the value.
    Equals(&'static str, Value),
    /// The column holds one of the values.
    In(&'static str, Vec<Value>),
    /// The column is greater than the value.
    Gt(&'static str, Value),
    /// The column is greater than or equal to the value.
    Gte(&'static str, Value),
    /// The column is less than the value.
    Lt(&'static str, Value),
    /// The column is less than or equal to the value.
    Lte(&'static str, Value),
    /// The column lies between the two values, inclusive.
    Between(&'static str, Value, Value),
    /// The text column contains the text, ignoring case as the database's `like` does.
    Contains(&'static str, String),
    /// The text column starts with the text, ignoring case as the database's `like` does.
    StartsWith(&'static str, String),
    /// The text column ends with the text, ignoring case as the database's `like` does.
    EndsWith(&'static str, String),
    /// The relation of this name relates a record whose key is one of the values.
    Related(&'static str, Vec<Value>),
    /// The relation of this name relates no record.
    Unrelated(&'static str),
    /// The translatable column holds no value in the content locale: the locale is absent from its
    /// map, or its value is blank, as an [`UntranslatedFilter`](super::UntranslatedFilter) asks.
    Untranslated(&'static str, String),
    /// Every one of the constraints holds, as a group of a query builder's rules asks.
    All(Vec<Constraint>),
    /// One of the constraints holds, as a query builder's "or" block asks.
    Any(Vec<Constraint>),
    /// The constraint doesn't hold, as a query builder's inverse operator asks.
    Not(Box<Constraint>),
    /// A filter's, a tab's or the search's closure narrows the query, with what it is
    /// given bound: the filter's value, the ternary filter's choice, or the search.
    Query(QueryCallback),
    /// The record's key is one of those that the query of a filter that
    /// [`Panel::resources_with`](crate::Panel::resources_with) adds selects from the tables of the plugin's own,
    /// with the filter's values bound.
    Keys(KeysCallback),
    /// The list shows the records in the trash beside the others, or alone, as a
    /// [`TrashedFilter`](super::TrashedFilter) asks. Without it, a resource that soft-deletes its
    /// records lists those outside the trash.
    Trashed(super::Trashed),
}

// The type must be `$ty<M>` whose `spec` has a `filter: Filter` member, and implement `TableFilter` itself.
macro_rules! filter {
    ($ty:ident) => {
        $crate::table::filter!($ty<M>);
    };
    ($ty:ident<$($param:ident),+>) => {
        impl<$($param),+> $ty<$($param),+> {
            /// Sets the key the filter reads from the query string. It defaults to the column's name.
            pub fn name(mut self, name: &'static str) -> Self {
                self.spec.filter.set_name(name);
                self
            }

            $crate::table::filter_modifiers!();
        }
    };
}

// A filter type that names itself, such as a `QueryFilter`, takes these alone.
macro_rules! filter_modifiers {
    () => {
        /// Sets the label. It defaults to the filter's name, as in "Email verified at".
        pub fn label(mut self, label: impl Into<$crate::i18n::Label>) -> Self {
            self.spec.filter.set_label(label.into());
            self
        }

        /// Shows the filter whatever the user chooses. Once one of a table's filters is always on,
        /// each of the others shows as the user adds it from an "Add filter" menu, or while it
        /// filters the list.
        pub fn always_visible(mut self) -> Self {
            self.spec.filter.set_always_visible();
            self
        }

        /// Shows the filter as a button of its own beside the list's search, which applies as it
        /// changes. A table promotes at most three of its filters, whose layout opens the others
        /// behind the Filters button.
        pub fn promoted(mut self) -> Self {
            self.spec.filter.set_promoted();
            self
        }

        /// Shows the filter only to the users whom `ability` allows, a policy method that takes no
        /// record, as in `OrderPolicy::view_finances`. It is checked on each request. Anyone else's
        /// list has no such filter: its value in the address, in a saved view and in a program's
        /// request is one of a filter that the table lacks, and its default doesn't apply.
        ///
        /// It tidies the list. The policy and the resource's `query` guard the records.
        pub fn visible_for<U, F, K>(mut self, ability: F) -> Self
        where
            U: Send + Sync + 'static,
            F: $crate::IntoAbility<U, (), K>,
            K: 'static,
        {
            self.spec
                .filter
                .set_visible_for($crate::resource::AnyAbility::new(ability));
            self
        }
    };
}

pub(crate) use {filter, filter_modifiers};

#[derive(Debug, Clone, Default)]
pub(crate) struct FiltersForm {
    pub defer: Option<bool>,
    pub width: Option<schema::Width>,
    pub max_height: Option<String>,
    pub parts: Vec<Arc<dyn FiltersFormPart>>,
    // The filters that the parts may name and the user doesn't see.
    pub withheld: Vec<&'static str>,
}

/// A grid of some of a table's filters in its filters form, in columns of its own:
///
/// ```ignore
/// table.filters_form_schema([FiltersGrid::new(6).filters(["stage", "author", "category", "tags", "featured", "created_at"])])
/// ```
#[derive(Debug, Clone)]
pub struct FiltersGrid {
    columns: Responsive<u8>,
    filters: Vec<&'static str>,
}

impl FiltersGrid {
    /// A grid of `columns` of equal width: a number, of which the container shows as many as keep 14rem each, or
    /// [`Responsive`](crate::schema::Responsive) of them, as in
    /// `FiltersGrid::new(Responsive::new(1).from(ContainerSize::Sm, 2).from(ContainerSize::Lg, 4))`.
    pub fn new(columns: impl Into<crate::schema::Columns>) -> Self {
        Self {
            columns: columns.into().into_responsive(),
            filters: Vec::new(),
        }
    }

    /// Lays out the filters of these names, in order.
    pub fn filters(mut self, names: impl IntoIterator<Item = &'static str>) -> Self {
        self.filters.extend(names);
        self
    }
}

/// Some of a table's filters under a heading in its filters form:
///
/// ```ignore
/// FiltersSection::new("Audience").columns(2).filters(["status", "locale"])
/// ```
#[derive(Debug, Clone)]
pub struct FiltersSection {
    heading: Label,
    description: Option<Label>,
    columns: Option<Responsive<u8>>,
    collapsible: bool,
    filters: Vec<&'static str>,
}

impl FiltersSection {
    /// A section under `heading`, whose filters take one column.
    pub fn new(heading: impl Into<Label>) -> Self {
        Self {
            heading: heading.into(),
            description: None,
            columns: None,
            collapsible: false,
            filters: Vec::new(),
        }
    }

    /// Sets the text under the heading.
    pub fn description(mut self, description: impl Into<Label>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Lays the section's filters out in `columns` of equal width, as [`FiltersGrid::new`] does.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.columns = Some(columns.into().into_responsive());
        self
    }

    /// Lets the heading fold the section away.
    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }

    /// Lays out the filters of these names, in order.
    pub fn filters(mut self, names: impl IntoIterator<Item = &'static str>) -> Self {
        self.filters.extend(names);
        self
    }
}

/// A part of a table's filters form: a [`FiltersGrid`] or a [`FiltersSection`].
pub trait FiltersFormPart: std::fmt::Debug + Send + Sync + 'static {
    /// The part's schema, in the request's locale.
    fn to_schema(&self) -> schema::FiltersFormComponent;
}

impl FiltersFormPart for FiltersGrid {
    fn to_schema(&self) -> schema::FiltersFormComponent {
        schema::FiltersFormComponent::Grid(schema::FiltersFormGrid {
            columns: self.columns,
            filters: self.filters.iter().map(|&name| name.to_owned()).collect(),
        })
    }
}

impl FiltersFormPart for FiltersSection {
    fn to_schema(&self) -> schema::FiltersFormComponent {
        schema::FiltersFormComponent::Section(schema::FiltersFormSection {
            heading: self.heading.text(),
            description: self.description.as_ref().map(Label::text),
            columns: self.columns,
            collapsible: self.collapsible,
            filters: self.filters.iter().map(|&name| name.to_owned()).collect(),
        })
    }
}

/// The parts that [`Table::filters_form_schema`](super::Table::filters_form_schema) accepts: a
/// tuple of up to 8 [`FiltersGrid`]s and [`FiltersSection`]s, or an array or `Vec` of one of them.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of filters form parts",
    label = "expected a tuple, array or `Vec` of `FiltersGrid`s and `FiltersSection`s",
    note = "write the parts as a tuple to mix them: `(FiltersSection::new(\"Audience\").filters([..]), \
            FiltersGrid::new(2).filters([..]))`"
)]
pub trait IntoFiltersFormParts {
    /// The parts, in order.
    fn into_parts(self) -> Vec<Arc<dyn FiltersFormPart>>;
}

impl<P: FiltersFormPart, const N: usize> IntoFiltersFormParts for [P; N] {
    fn into_parts(self) -> Vec<Arc<dyn FiltersFormPart>> {
        self.into_iter().map(|part| Arc::new(part) as _).collect()
    }
}

impl<P: FiltersFormPart> IntoFiltersFormParts for Vec<P> {
    fn into_parts(self) -> Vec<Arc<dyn FiltersFormPart>> {
        self.into_iter().map(|part| Arc::new(part) as _).collect()
    }
}

macro_rules! tuple_parts {
    ($($p:ident),+) => {
        impl<$($p: FiltersFormPart),+> IntoFiltersFormParts for ($($p,)+) {
            #[allow(non_snake_case)]
            fn into_parts(self) -> Vec<Arc<dyn FiltersFormPart>> {
                let ($($p,)+) = self;
                vec![$(Arc::new($p)),+]
            }
        }
    };
}

tuple_parts!(P1);
tuple_parts!(P1, P2);
tuple_parts!(P1, P2, P3);
tuple_parts!(P1, P2, P3, P4);
tuple_parts!(P1, P2, P3, P4, P5);
tuple_parts!(P1, P2, P3, P4, P5, P6);
tuple_parts!(P1, P2, P3, P4, P5, P6, P7);
tuple_parts!(P1, P2, P3, P4, P5, P6, P7, P8);

pub(crate) fn is_css_length(height: &str) -> bool {
    let number = ["px", "rem", "em", "dvh", "svh", "vh"]
        .iter()
        .find_map(|unit| height.strip_suffix(unit));
    number.is_some_and(|number| {
        !number.is_empty()
            && number
                .chars()
                .all(|character| character.is_ascii_digit() || character == '.')
            && number.parse::<f64>().is_ok_and(|number| number > 0.0)
    })
}

/// The parts of a filters form with the filters that `is_shown` keeps, without a part that has none of them.
pub(crate) fn shown_parts(
    mut parts: Vec<schema::FiltersFormComponent>,
    is_shown: impl Fn(&str) -> bool,
) -> Vec<schema::FiltersFormComponent> {
    parts.retain_mut(|part| {
        let filters = match part {
            schema::FiltersFormComponent::Grid(grid) => &mut grid.filters,
            schema::FiltersFormComponent::Section(section) => &mut section.filters,
        };
        filters.retain(|name| is_shown(name));
        !filters.is_empty()
    });
    parts
}

pub(crate) fn filters_form_problems(owner: &str, table: &schema::Table) -> Vec<String> {
    let mut named: Vec<&str> = Vec::new();
    let mut problems = Vec::new();
    for part in &table.filters_form_schema {
        let names = match part {
            schema::FiltersFormComponent::Grid(grid) => &grid.filters,
            schema::FiltersFormComponent::Section(section) => &section.filters,
        };
        for name in names {
            if named.contains(&name.as_str()) {
                problems.push(format!(
                    "{owner}'s filters form lays the `{name}` filter out twice: keep one"
                ));
            } else if !table.filters.iter().any(|filter| filter.name == *name) {
                problems.push(format!(
                    "{owner}'s filters form lays out a `{name}` filter, which isn't among its table's filters: add \
                     it to `filters` too"
                ));
            }
            named.push(name);
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_json_value_is_the_text_the_query_string_would_carry() {
        assert_eq!(FilterValue::from_json(&json!("draft")), Some("draft".into()));
        assert_eq!(FilterValue::from_json(&json!(3)), Some("3".into()));
        assert_eq!(FilterValue::from_json(&json!(true)), Some("true".into()));
        assert_eq!(FilterValue::from_json(&json!([1, "two"])), Some(["1", "two"].into()));
        assert_eq!(FilterValue::from_json(&json!([{ "nested": 1 }])), None);
        assert_eq!(FilterValue::from_json(&Value::Null), None);
        assert_eq!(
            FilterValue::from_json(&json!({ "min": 5, "max": null, "tags": ["a"] })),
            Some(FilterValue::Fields(BTreeMap::from([
                ("min".to_owned(), "5".into()),
                ("tags".to_owned(), ["a"].into()),
            ])))
        );
    }

    #[test]
    fn a_value_is_one_or_a_list() {
        let one = FilterValue::from("1");
        assert_eq!(one.as_str(), Some("1"));
        assert_eq!(one.values(), ["1"]);
        assert!(one.is_on() && FilterValue::from("true").is_on());
        assert_eq!(serde_json::to_value(&one).unwrap(), json!("1"));

        let many = FilterValue::from(["draft", "published"]);
        assert_eq!(many.as_str(), None);
        assert_eq!(many.values(), ["draft", "published"]);
        assert!(!many.is_on() && !FilterValue::from("0").is_on() && !FilterValue::from(["1"]).is_on());
        assert_eq!(serde_json::to_value(&many).unwrap(), json!(["draft", "published"]));
    }

    fn read(query: &[(&str, &str)]) -> BTreeMap<String, FilterValue> {
        let mut filters = BTreeMap::new();
        for (key, value) in query {
            read_filter_key(&mut filters, key, value);
        }
        filters
    }

    #[test]
    fn keys_nest_into_fields_and_lists() {
        let filters = read(&[
            ("[status]", "draft"),
            ("[tags][]", "rust"),
            ("[tags][]", "web"),
            ("[reading][min]", "5"),
            ("[builder][0][constraint]", "email"),
            ("[builder][0][value][]", "a"),
            ("[stage][0]", "pitch"),
            ("[stage][1]", "ready"),
        ]);
        assert_eq!(
            serde_json::to_value(&filters).unwrap(),
            json!({
                "status": "draft",
                "tags": ["rust", "web"],
                "reading": { "min": "5" },
                "builder": { "0": { "constraint": "email", "value": ["a"] } },
                "stage": ["pitch", "ready"],
            })
        );
        assert_eq!(filters["reading"].to_json(), json!({ "min": "5" }));
        assert_eq!(filters["reading"].values(), [] as [String; 0]);
        assert_eq!(
            serde_json::from_value::<FilterValue>(json!({ "min": "5" })).unwrap(),
            FilterValue::from([("min", "5".into())])
        );
    }

    #[test]
    fn keys_that_dont_close_nest_too_deep_or_hold_too_many_values_are_ignored() {
        let deep = format!("[x]{}", "[a]".repeat(MAX_FILTER_DEPTH + 1));
        let filters = read(&[("[a", "1"), ("[]", "1"), ("[b]x", "1"), (&deep, "1")]);
        assert!(filters.is_empty(), "{filters:?}");
        let mut filters = BTreeMap::new();
        for index in 0..MAX_FILTER_VALUES + 5 {
            read_filter_key(&mut filters, &format!("[builder][{index}][value]"), "x");
        }
        assert_eq!(filters["builder"].len(), MAX_FILTER_VALUES);
    }
}
