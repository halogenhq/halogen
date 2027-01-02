use std::collections::HashMap;
use std::marker::PhantomData;

use laravel::db::{self, Builder, Condition, Expr, Row, Selection, col, raw};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil};
use serde_json::{Map, Value, json};

use super::{GroupSpec, TableSpec};
use crate::form::to_wire;
use crate::i18n::{Label, tag_of};
use crate::resource::TableQuery;
use crate::resource::engine::conditions::condition;
use crate::resource::engine::model::ModelFacts;
use crate::resource::engine::query::ModelQuery;
use crate::schema::props::{ColumnSummaries, RecordGroup};
use crate::schema::{self, SummaryKind};
use crate::widgets::{Number, Summable, decimal_average};

/// A column type whose smallest and largest values a [`Range`] reads: a number, text, a date or a
/// moment, or an `Option` of one.
#[diagnostic::on_unimplemented(
    message = "a range can't summarize a column of type `{Self}`",
    label = "this column has no order that a range reads",
    note = "`Range` takes an integer, `f32`, `f64`, `Decimal`, `String`, `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one"
)]
pub trait Ranged {
    /// How the column's smallest and largest values are read.
    const VALUES: RangeValues;
}

/// How a [`Range`] reads its column's values, which says how the browser receives them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RangeValues {
    /// Numbers of this kind.
    Number(Number),
    /// Text, in the database's order.
    Text,
    /// Instants, as the records carry them.
    Timestamp,
    /// Calendar dates.
    Date,
    /// Dates with a time of day.
    DateTime,
}

macro_rules! ranged {
    ($($ty:ty => $values:expr),* $(,)?) => {
        $(impl Ranged for $ty {
            const VALUES: RangeValues = $values;
        })*
    };
}

ranged!(
    i8 => RangeValues::Number(Number::Integer),
    i16 => RangeValues::Number(Number::Integer),
    i32 => RangeValues::Number(Number::Integer),
    i64 => RangeValues::Number(Number::Integer),
    u8 => RangeValues::Number(Number::Integer),
    u16 => RangeValues::Number(Number::Integer),
    u32 => RangeValues::Number(Number::Integer),
    u64 => RangeValues::Number(Number::Integer),
    usize => RangeValues::Number(Number::Integer),
    f32 => RangeValues::Number(Number::Float),
    f64 => RangeValues::Number(Number::Float),
    Decimal => RangeValues::Number(Number::Decimal),
    String => RangeValues::Text,
    Timestamp => RangeValues::Timestamp,
    civil::Date => RangeValues::Date,
    civil::DateTime => RangeValues::DateTime,
);

impl<T: Ranged> Ranged for Option<T> {
    const VALUES: RangeValues = T::VALUES;
}

/// A summary of a column, as [`TextColumn::summarize`](super::TextColumn::summarize) keeps it:
/// what it computes, how its value reads, and its label and locale.
#[derive(Debug, Clone)]
pub struct Summary {
    kind: SummaryKind,
    values: Values,
    label: Option<Label>,
    locale: Option<String>,
    icons: bool,
    custom: Option<Custom>,
}

// A custom summary's name and the aggregate that it selects.
#[derive(Debug, Clone)]
struct Custom {
    name: &'static str,
    aggregate: Expr,
}

#[derive(Debug, Clone, Copy)]
enum Values {
    Count,
    Number(Number),
    Range(RangeValues),
}

impl Summary {
    /// What the summary computes.
    pub fn kind(&self) -> SummaryKind {
        self.kind
    }

    /// Whether the summary counts each icon of an [`IconColumn`](super::IconColumn) apart.
    pub(crate) fn counts_icons(&self) -> bool {
        self.icons
    }

    /// The name of a [`CustomSummary`], none for a summary of a kind of Halogen's.
    pub fn name(&self) -> Option<&'static str> {
        self.custom.as_ref().map(|custom| custom.name)
    }

    pub(crate) fn to_schema(&self) -> schema::Summarizer {
        let label = match (&self.label, self.name()) {
            (Some(label), _) => Some(label.text()),
            (None, Some(name)) => Some(Label::attribute(name).text()),
            (None, None) => None,
        };
        schema::Summarizer {
            kind: self.kind,
            icons: self.icons,
            label,
            locale: self.locale.clone(),
            name: self.name().map(str::to_owned),
            plain: self.custom.is_some() && matches!(self.values, Values::Range(RangeValues::Text)),
        }
    }
}

macro_rules! summarizer {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Default)]
        pub struct $name {
            label: Option<Label>,
            locale: Option<String>,
            icons: bool,
        }

        impl $name {
            /// The summary, headed by its kind's word unless [`label`](Self::label) gives another.
            pub fn new() -> Self {
                Self::default()
            }

            /// Heads the summary's value with `label` rather than the kind's word.
            pub fn label(mut self, label: impl Into<Label>) -> Self {
                self.label = Some(label.into());
                self
            }

            /// Writes the summary's value in the BCP 47 locale `locale`, such as `"vi-VN"`, rather
            /// than the column's or the panel's.
            ///
            /// # Panics
            ///
            /// When `locale` isn't a BCP 47 language tag, so that the panel fails to boot.
            #[track_caller]
            pub fn locale(mut self, locale: &str) -> Self {
                let tag = match tag_of(locale) {
                    Ok(tag) => tag,
                    Err(problem) => panic!("the locale of the {} summary: {problem}", stringify!($name)),
                };
                self.locale = Some(tag);
                self
            }

            fn summary(self, kind: SummaryKind, values: Values) -> Summary {
                Summary {
                    kind,
                    values,
                    label: self.label,
                    locale: self.locale,
                    icons: self.icons,
                    custom: None,
                }
            }
        }
    };
}

summarizer!(
    /// The sum of a numeric column's values, `0` without any, in the column's own kind of number.
    Sum
);
summarizer!(
    /// The average of a numeric column's values that aren't empty: a float, but a `Decimal`
    /// column's is divided exactly and rounded to the column's scale, a tie away from zero.
    Average
);
summarizer!(
    /// How many records have a value of the column.
    Count
);

impl Count {
    /// Counts the records of each value that an [`IconColumn`](super::IconColumn) draws an icon for,
    /// beside their total, and shows each icon with its count: `true` and `false` for a
    /// [`boolean`](super::IconColumn::boolean) column, else the values that its
    /// [`icons`](super::IconColumn::icons) name.
    pub fn icons(mut self) -> Self {
        self.icons = true;
        self
    }

    pub(crate) fn into_summary(self) -> Summary {
        self.summary(SummaryKind::Count, Values::Count)
    }
}
summarizer!(
    /// The smallest and the largest value of a column of numbers, text, dates or moments.
    Range
);

/// A summary of the column's own: what `aggregate`, an aggregate of the records' columns, gives over
/// the records that the summary covers, read as a `T`. It joins the query that reads the column's other
/// summaries, for the page, all the matching records and each group, so it costs no query of its own.
/// A number or a moment shows as the column writes its values, and text as it is.
///
/// ```ignore
/// TextColumn::new(Post::title).summarize(CustomSummary::<i64>::new("writers", Post::user_id.count_distinct()))
/// ```
#[derive(Debug, Clone)]
pub struct CustomSummary<T> {
    name: &'static str,
    aggregate: Expr,
    label: Option<Label>,
    locale: Option<String>,
    value: PhantomData<fn() -> T>,
}

impl<T: Ranged> CustomSummary<T> {
    /// The summary named `name`, a lowercase identifier such as `"writers"`, under which the list's
    /// summaries carry its value, headed by what the panel's catalog calls the name, or else the name
    /// in sentence case.
    ///
    /// # Panics
    ///
    /// When `name` isn't a lowercase identifier of letters, digits and underscores, so that the panel
    /// fails to boot.
    #[track_caller]
    pub fn new(name: &'static str, aggregate: Expr) -> Self {
        let mut chars = name.chars();
        let is_identifier = chars.next().is_some_and(|first| first.is_ascii_lowercase())
            && chars.all(|char| char.is_ascii_lowercase() || char.is_ascii_digit() || char == '_');
        assert!(
            is_identifier,
            "the custom summary `{name}`: a summary's name is a lowercase identifier, such as `writers`"
        );
        Self {
            name,
            aggregate,
            label: None,
            locale: None,
            value: PhantomData,
        }
    }

    /// Heads the summary's value with `label` rather than its name.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Writes the summary's value in the BCP 47 locale `locale`, such as `"vi-VN"`, rather than the
    /// column's or the panel's.
    ///
    /// # Panics
    ///
    /// When `locale` isn't a BCP 47 language tag, so that the panel fails to boot.
    #[track_caller]
    pub fn locale(mut self, locale: &str) -> Self {
        let tag = match tag_of(locale) {
            Ok(tag) => tag,
            Err(problem) => panic!("the locale of the custom summary `{}`: {problem}", self.name),
        };
        self.locale = Some(tag);
        self
    }
}

impl<V, T: Ranged> Summarizer<V> for CustomSummary<T> {
    fn into_summary(self) -> Summary {
        Summary {
            kind: SummaryKind::Custom,
            values: Values::Range(T::VALUES),
            label: self.label,
            locale: self.locale,
            icons: false,
            custom: Some(Custom {
                name: self.name,
                aggregate: self.aggregate,
            }),
        }
    }
}

impl<V, T: Ranged> IntoSummarizers<V> for CustomSummary<T> {
    fn into_summaries(self) -> Vec<Summary> {
        vec![Summarizer::<V>::into_summary(self)]
    }
}

/// A summary that a column of type `V` takes.
#[diagnostic::on_unimplemented(
    message = "a `{Self}` can't summarize a column of type `{V}`",
    label = "this summary doesn't take the column's type",
    note = "`Sum` and `Average` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `Range` also takes text, dates and moments; `Count` takes any column"
)]
pub trait Summarizer<V> {
    /// The summary, without the column's type.
    fn into_summary(self) -> Summary;
}

impl<V: Summable> Summarizer<V> for Sum {
    fn into_summary(self) -> Summary {
        self.summary(SummaryKind::Sum, Values::Number(V::NUMBER))
    }
}

impl<V: Summable> Summarizer<V> for Average {
    fn into_summary(self) -> Summary {
        let number = match V::NUMBER {
            Number::Decimal => Number::Decimal,
            _ => Number::Float,
        };
        self.summary(SummaryKind::Average, Values::Number(number))
    }
}

impl<V> Summarizer<V> for Count {
    fn into_summary(self) -> Summary {
        Count::into_summary(self)
    }
}

impl<V: Ranged> Summarizer<V> for Range {
    fn into_summary(self) -> Summary {
        self.summary(SummaryKind::Range, Values::Range(V::VALUES))
    }
}

/// The summaries that [`TextColumn::summarize`](super::TextColumn::summarize) takes: one, or a
/// tuple of up to four of different kinds, as `(Sum::new(), Average::new())`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of summaries of a column of type `{V}`",
    label = "expected a summary, or a tuple of summaries",
    note = "write several summaries as a tuple: `(Sum::new(), Average::new())`"
)]
pub trait IntoSummarizers<V> {
    /// The summaries, without the column's type.
    fn into_summaries(self) -> Vec<Summary>;
}

#[track_caller]
pub(crate) fn add_summaries<V>(known: &mut Vec<Summary>, summaries: impl IntoSummarizers<V>, column: &str) {
    for summary in summaries.into_summaries() {
        assert!(
            !summary.counts_icons(),
            "the `{column}` column counts its icons, which only an `IconColumn` draws: drop `Count::icons`"
        );
        assert!(
            !known
                .iter()
                .any(|one| one.kind() == summary.kind() && one.name() == summary.name()),
            "the `{column}` column summarizes its values with two {} summaries",
            summary.name().unwrap_or(summary.kind().as_str())
        );
        known.push(summary);
    }
}

macro_rules! one_summarizer {
    ($($name:ident),*) => {
        $(impl<V> IntoSummarizers<V> for $name
        where
            $name: Summarizer<V>,
        {
            fn into_summaries(self) -> Vec<Summary> {
                vec![Summarizer::<V>::into_summary(self)]
            }
        })*
    };
}

one_summarizer!(Sum, Average, Count, Range);

macro_rules! tuple_summarizers {
    ($($s:ident),+) => {
        impl<V, $($s: Summarizer<V>),+> IntoSummarizers<V> for ($($s,)+) {
            fn into_summaries(self) -> Vec<Summary> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($s,)+) = self;
                vec![$($s.into_summary()),+]
            }
        }
    };
}

tuple_summarizers!(A);
tuple_summarizers!(A, B);
tuple_summarizers!(A, B, C);
tuple_summarizers!(A, B, C, D);

impl TableSpec {
    /// The names of the custom summaries of the table's columns, which only a model's query computes.
    pub(crate) fn custom_summaries(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.columns
            .iter()
            .flat_map(|column| column.summaries())
            .filter_map(Summary::name)
    }

    /// Whether a column that the table shows summarizes its values.
    pub fn has_summaries(&self) -> bool {
        self.shown_columns().any(|column| !column.summaries().is_empty())
    }

    // The values of the summaries of the columns that the table shows, over `records`, by column name and then by kind,
    // in one query. A column that `visible_for` withholds from the user isn't summarized for them.
    pub(crate) async fn summarize(&self, model: &ModelFacts, records: ModelQuery) -> laravel::Result<ColumnSummaries> {
        let columns = self.summarized_columns();
        let selections = selections(model, &columns);
        if selections.is_empty() {
            return Ok(ColumnSummaries::new());
        }
        // A model query selects the model's columns alone: `select_column` makes it one that selects the aggregates
        // instead.
        let row = records
            .unordered()
            .select_column(model.key_column())
            .select(selections)
            .into_query()
            .select_one()
            .await?;
        row.map_or_else(|| Ok(ColumnSummaries::new()), |row| values(&row, &columns))
    }

    // The values that `summarize` gives over each of `groups`, in their order and in one query: those of `records` that
    // have the value of `column` that the record of the group's key has, or none when the group is of the records
    // without one, as its `bool` says. The groups join the records by the value that the group's record holds in the
    // database, so that the engine compares the values as it groups them, and none is read here to tell the groups
    // apart.
    pub(crate) async fn summarize_groups(
        &self,
        model: &ModelFacts,
        records: ModelQuery,
        column: &str,
        blank: Condition,
        groups: &[(Value, bool)],
    ) -> laravel::Result<Vec<ColumnSummaries>> {
        let columns = self.summarized_columns();
        let selections = selections(model, &columns);
        let connection = model.connection()?;
        let column = model.column(column);
        let (key, value) = (
            col(format!("{GROUPS}.{GROUP_KEY}")),
            col(format!("{GROUPS}.{GROUP_VALUE}")),
        );
        let summed = |records: ModelQuery, blank: bool, on: Condition| {
            let keys: Vec<Expr> = groups
                .iter()
                .filter(|(_, is_blank)| *is_blank == blank)
                .filter_map(|(key, _)| model.decode_key(key))
                .collect();
            if keys.is_empty() {
                return None;
            }
            let samples = connection
                .table(model.table)
                .select((model.key_column().alias(GROUP_KEY), column.clone().alias(GROUP_VALUE)))
                .filter(model.key_column().is_in(keys));
            let mut selected = selections.clone();
            selected.push(key.clone().alias(GROUP_KEY));
            Some(
                records
                    .unordered()
                    .select_column(key.clone())
                    .join(db::sub(samples, GROUPS), on)
                    .select(selected)
                    .group_by([key.clone()]),
            )
        };
        let of_values = summed(records.clone(), false, column.clone().eq(value.clone()));
        let of_none = summed(records.filter(blank), true, key.clone().is_not_null());
        let queries: Vec<Builder> = of_values.into_iter().chain(of_none).collect();
        if queries.is_empty() {
            return Ok(vec![ColumnSummaries::new(); groups.len()]);
        }
        let mut by_key = HashMap::new();
        for row in db::union_all(queries).into_query().select().await? {
            by_key.insert(model.row_key_text(&row, GROUP_KEY)?, values(&row, &columns)?);
        }
        Ok(groups
            .iter()
            .map(|(key, _)| {
                model
                    .record()
                    .key_text(key)
                    .and_then(|key| by_key.remove(&key))
                    .unwrap_or_default()
            })
            .collect())
    }

    // The values that `summarize` gives over each of `groups`, those of a page grouped by `group`, the day of a moment, in
    // their order and in one query: those of `records` within the group's day in the panel's time zone, or without a
    // moment for the group of the records without one.
    pub(crate) async fn summarize_days(
        &self,
        model: &ModelFacts,
        records: ModelQuery,
        group: &GroupSpec,
        groups: &[RecordGroup],
    ) -> laravel::Result<Vec<ColumnSummaries>> {
        let columns = self.summarized_columns();
        let selections = selections(model, &columns);
        let queries: Vec<Builder> = groups
            .iter()
            .enumerate()
            .filter_map(|(index, record_group)| {
                let within = match &record_group.key {
                    Some(day) => condition(model, group.day(day)?)?,
                    None => model.column(group.name()).is_null(),
                };
                let mut selected = selections.clone();
                selected.push(db::expr(index as i64).alias(GROUP_KEY));
                Some(
                    records
                        .clone()
                        .filter(within)
                        .unordered()
                        .select_column(model.key_column())
                        .select(selected),
                )
            })
            .collect();
        let mut summaries = vec![ColumnSummaries::new(); groups.len()];
        if queries.is_empty() {
            return Ok(summaries);
        }
        for row in db::union_all(queries).into_query().select().await? {
            let index = usize::try_from(row.try_get::<i64>(GROUP_KEY)?).ok();
            if let Some(summary) = index.and_then(|index| summaries.get_mut(index)) {
                *summary = values(&row, &columns)?;
            }
        }
        Ok(summaries)
    }

    // The values that `summarize` gives, over `rows`, the records of a source as they serialize, in the column's own
    // order: text by its bytes, numbers by value and moments by time, where the database orders text by its
    // collation.
    pub(crate) fn summarize_rows(&self, rows: &[Value]) -> laravel::Result<ColumnSummaries> {
        let mut values = ColumnSummaries::new();
        for column in self.summarized_columns() {
            let held: Vec<&Value> = rows
                .iter()
                .filter_map(|row| row.get(column.name))
                .filter(|value| !value.is_null())
                .collect();
            let summaries = values.entry(column.name.to_owned()).or_default();
            for summary in column.summaries {
                summaries.insert(summary.kind.as_str().to_owned(), summed(summary, &held)?);
                if summary.icons {
                    let counts = column
                        .icons
                        .iter()
                        .map(|icon| json!({ "value": icon, "count": held.iter().filter(|value| **value == icon).count() }))
                        .collect();
                    summaries.insert("icons".to_owned(), Value::Array(counts));
                }
            }
        }
        Ok(values)
    }

    fn summarized_columns(&self) -> Vec<Summarized<'_>> {
        self.shown_columns()
            .filter(|column| !column.summaries().is_empty())
            .map(|column| Summarized {
                name: column.column().name(),
                summaries: column.summaries(),
                icons: column.icon_values(),
            })
            .collect()
    }

    /// The group of `query` when the list summarizes each group's records: by a column's values, by
    /// a related record or by the day of a moment, which falls in the panel's time zone.
    pub fn summarized_group(&self, query: &TableQuery) -> Option<&GroupSpec> {
        self.query_group(query)
            .map(|(group, _)| group)
            .filter(|_| self.has_summaries())
    }
}

const GROUPS: &str = "halogen_groups";
const GROUP_KEY: &str = "halogen_group_key";
const GROUP_VALUE: &str = "halogen_group_value";

// A shown column's summaries, with the values whose icons a count of them counts.
struct Summarized<'a> {
    name: &'a str,
    summaries: &'a [Summary],
    icons: Vec<Value>,
}

fn selections(model: &ModelFacts, columns: &[Summarized<'_>]) -> Vec<Selection> {
    let mut selections = Vec::new();
    for (index, column) in columns.iter().enumerate() {
        let summarized = model.column(column.name);
        for summary in column.summaries {
            let alias = alias(index, summary);
            selections.extend(selections_of(&summarized, summary, &alias));
            if summary.icons {
                for (position, value) in column.icons.iter().enumerate() {
                    let value = match value {
                        Value::Bool(value) => db::Value::Boolean(Some(*value)),
                        Value::String(value) => db::Value::Text(Some(value.as_str().into())),
                        Value::Number(value) => match value.as_i64() {
                            Some(value) => db::Value::BigInteger(Some(value)),
                            None => db::Value::Double(value.as_f64()),
                        },
                        // A column holds no list or object that one value of its icons could equal.
                        Value::Null | Value::Array(_) | Value::Object(_) => continue,
                    };
                    let counted = raw!("count(case when {summarized} = {value} then 1 end)");
                    selections.push(counted.alias(format!("{alias}_icon_{position}")));
                }
            }
        }
    }
    selections
}

fn values(row: &Row, columns: &[Summarized<'_>]) -> laravel::Result<ColumnSummaries> {
    let mut values = ColumnSummaries::new();
    for (index, column) in columns.iter().enumerate() {
        let summaries = values.entry(column.name.to_owned()).or_default();
        for summary in column.summaries {
            let alias = alias(index, summary);
            let value = read(row, summary, &alias)?;
            match summary.name() {
                Some(name) => {
                    let custom = summaries
                        .entry(CUSTOM.to_owned())
                        .or_insert_with(|| Value::Object(Map::new()));
                    if let Value::Object(custom) = custom {
                        custom.insert(name.to_owned(), value);
                    }
                }
                None => {
                    summaries.insert(summary.kind.as_str().to_owned(), value);
                }
            }
            if summary.icons {
                let mut counts = Vec::with_capacity(column.icons.len());
                for (position, value) in column.icons.iter().enumerate() {
                    let count = match value {
                        Value::Null | Value::Array(_) | Value::Object(_) => 0,
                        _ => row
                            .try_get::<Option<i64>>(format!("{alias}_icon_{position}"))?
                            .unwrap_or_default(),
                    };
                    counts.push(json!({ "value": value, "count": count }));
                }
                summaries.insert("icons".to_owned(), Value::Array(counts));
            }
        }
    }
    Ok(values)
}

// Where the summaries carry the values of a column's custom summaries, by their names.
const CUSTOM: &str = "custom";

fn alias(column: usize, summary: &Summary) -> String {
    match summary.name() {
        Some(name) => format!("summary_{column}_custom_{name}"),
        None => format!("summary_{column}_{}", summary.kind.as_str()),
    }
}

fn selections_of(column: &Expr, summary: &Summary, alias: &str) -> Vec<Selection> {
    match (summary.kind, summary.values) {
        (SummaryKind::Custom, _) => summary
            .custom
            .iter()
            .map(|custom| custom.aggregate.clone().alias(alias))
            .collect(),
        (SummaryKind::Count, _) => vec![column.clone().count().alias(alias)],
        (SummaryKind::Sum, _) => vec![column.clone().sum().alias(alias)],
        // A `Decimal` average divides the exact sum by the count, as a stat's does.
        (SummaryKind::Average, Values::Number(Number::Decimal)) => vec![
            column.clone().sum().alias(alias),
            column.clone().count().alias(format!("{alias}_count")),
        ],
        (SummaryKind::Average, _) => vec![column.clone().avg().alias(alias)],
        (SummaryKind::Range, _) => vec![
            column.clone().min().alias(format!("{alias}_min")),
            column.clone().max().alias(format!("{alias}_max")),
        ],
    }
}

fn read(row: &Row, summary: &Summary, alias: &str) -> laravel::Result<Value> {
    Ok(match (summary.kind, summary.values) {
        (SummaryKind::Custom, Values::Range(values)) => bound(row, alias, values)?,
        (SummaryKind::Count, _) => to_wire(json!(row.try_get::<Option<i64>>(alias)?.unwrap_or_default())),
        (SummaryKind::Sum, Values::Number(Number::Float)) => {
            json!(row.try_get::<Option<f64>>(alias)?.unwrap_or_default())
        }
        // SQL's SUM of no rows is NULL, where Laravel's `sum` is 0.
        (SummaryKind::Sum, Values::Number(number)) => {
            number.to_json(Some(row.try_get::<Option<Decimal>>(alias)?.unwrap_or_default()))
        }
        (SummaryKind::Average, Values::Number(Number::Decimal)) => {
            let count = row
                .try_get::<Option<i64>>(format!("{alias}_count"))?
                .unwrap_or_default();
            Number::Decimal.to_json(decimal_average(row.try_get::<Option<Decimal>>(alias)?, count))
        }
        (SummaryKind::Average, _) => json!(row.try_get::<Option<f64>>(alias)?),
        (SummaryKind::Range, Values::Range(values)) => json!({
            "min": bound(row, &format!("{alias}_min"), values)?,
            "max": bound(row, &format!("{alias}_max"), values)?,
        }),
        (SummaryKind::Sum | SummaryKind::Range | SummaryKind::Custom, _) => Value::Null,
    })
}

// What `summary` gives over `values`, those of a column that aren't empty, as `read` gives it of the database's
// aggregates.
fn summed(summary: &Summary, values: &[&Value]) -> laravel::Result<Value> {
    let floats = || values.iter().filter_map(|value| value.as_f64());
    let decimals = || -> laravel::Result<Vec<Decimal>> {
        Ok(values
            .iter()
            .map(|value| serde_json::from_value::<Decimal>((*value).clone()))
            .collect::<Result<_, _>>()?)
    };
    let count = i64::try_from(values.len()).unwrap_or(i64::MAX);
    Ok(match (summary.kind, summary.values) {
        (SummaryKind::Count, _) => to_wire(json!(count)),
        (SummaryKind::Sum, Values::Number(Number::Float)) => json!(floats().sum::<f64>()),
        (SummaryKind::Sum, Values::Number(number)) => number.to_json(Some(decimals()?.into_iter().sum())),
        (SummaryKind::Average, Values::Number(Number::Decimal)) => {
            Number::Decimal.to_json(decimal_average(Some(decimals()?.into_iter().sum()), count))
        }
        (SummaryKind::Average, _) => json!((count > 0).then(|| floats().sum::<f64>() / count as f64)),
        (SummaryKind::Range, Values::Range(kind)) => {
            let (min, max) = extremes(values, kind)?;
            json!({ "min": min, "max": max })
        }
        // A source's table refuses a custom summary, whose aggregate it has no query for.
        (SummaryKind::Sum | SummaryKind::Range | SummaryKind::Custom, _) => Value::Null,
    })
}

// The smallest and the largest of `values`, as a database's `min` and `max` give them.
fn extremes(values: &[&Value], kind: RangeValues) -> laravel::Result<(Value, Value)> {
    fn by<T: Ord + serde::de::DeserializeOwned>(values: &[&Value]) -> laravel::Result<(Value, Value)> {
        let mut keyed = Vec::with_capacity(values.len());
        for value in values {
            keyed.push((serde_json::from_value::<T>((*value).clone())?, *value));
        }
        let min = keyed
            .iter()
            .min_by(|a, b| a.0.cmp(&b.0))
            .map(|(_, value)| (*value).clone());
        let max = keyed
            .iter()
            .max_by(|a, b| a.0.cmp(&b.0))
            .map(|(_, value)| (*value).clone());
        Ok((min.unwrap_or(Value::Null), max.unwrap_or(Value::Null)))
    }
    Ok(match kind {
        RangeValues::Number(Number::Float) => {
            let floats = values.iter().filter_map(|value| value.as_f64());
            (
                json!(floats.clone().min_by(f64::total_cmp)),
                json!(floats.max_by(f64::total_cmp)),
            )
        }
        RangeValues::Number(number) => {
            let decimals = values
                .iter()
                .map(|value| serde_json::from_value::<Decimal>((*value).clone()))
                .collect::<Result<Vec<_>, _>>()?;
            (
                number.to_json(decimals.iter().min().cloned()),
                number.to_json(decimals.iter().max().cloned()),
            )
        }
        RangeValues::Text => by::<String>(values)?,
        RangeValues::Timestamp => by::<Timestamp>(values)?,
        RangeValues::Date => by::<civil::Date>(values)?,
        RangeValues::DateTime => by::<civil::DateTime>(values)?,
    })
}

fn bound(row: &Row, alias: &str, values: RangeValues) -> laravel::Result<Value> {
    Ok(match values {
        RangeValues::Number(Number::Float) => json!(row.try_get::<Option<f64>>(alias)?),
        RangeValues::Number(number) => number.to_json(row.try_get::<Option<Decimal>>(alias)?),
        RangeValues::Text => json!(row.try_get::<Option<String>>(alias)?),
        RangeValues::Timestamp => serde_json::to_value(row.try_get::<Option<Timestamp>>(alias)?)?,
        RangeValues::Date => serde_json::to_value(row.try_get::<Option<civil::Date>>(alias)?)?,
        RangeValues::DateTime => serde_json::to_value(row.try_get::<Option<civil::DateTime>>(alias)?)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(summaries: Vec<Summary>) -> Vec<SummaryKind> {
        summaries.iter().map(Summary::kind).collect()
    }

    #[test]
    fn a_tuple_lists_its_summaries_in_order() {
        let summaries = IntoSummarizers::<Option<i64>>::into_summaries((Sum::new(), Average::new(), Count::new()));
        assert_eq!(
            kinds(summaries),
            [SummaryKind::Sum, SummaryKind::Average, SummaryKind::Count]
        );
        let summaries = IntoSummarizers::<Timestamp>::into_summaries(Range::new());
        assert_eq!(kinds(summaries), [SummaryKind::Range]);
    }

    #[test]
    fn an_average_is_a_float_but_a_decimal_columns() {
        let average = |summaries: Vec<Summary>| match summaries[0].values {
            Values::Number(number) => number,
            values => panic!("an average read as {values:?}"),
        };
        assert_eq!(
            average(IntoSummarizers::<i32>::into_summaries(Average::new())),
            Number::Float
        );
        assert_eq!(
            average(IntoSummarizers::<Option<Decimal>>::into_summaries(Average::new())),
            Number::Decimal
        );
        assert_eq!(
            average(IntoSummarizers::<u64>::into_summaries(Sum::new())),
            Number::Integer
        );
    }

    #[test]
    fn a_summary_carries_its_label_and_locale_into_the_schema() {
        let summary = Summarizer::<i64>::into_summary(Sum::new().label("Total fees").locale("vi-VN"));
        assert_eq!(
            serde_json::to_value(summary.to_schema()).unwrap(),
            json!({ "kind": "sum", "label": "Total fees", "locale": "vi-VN" })
        );
        let summary = Summarizer::<String>::into_summary(Count::new());
        assert_eq!(
            serde_json::to_value(summary.to_schema()).unwrap(),
            json!({ "kind": "count" })
        );
    }

    #[test]
    fn a_custom_summary_carries_its_name_and_how_its_value_reads_into_the_schema() {
        let writers = Summarizer::<String>::into_summary(CustomSummary::<i64>::new(
            "writers",
            col("posts.user_id").count_distinct(),
        ));
        assert_eq!(
            serde_json::to_value(writers.to_schema()).unwrap(),
            json!({ "kind": "custom", "label": "Writers", "name": "writers" })
        );
        assert_eq!(alias(0, &writers), "summary_0_custom_writers");
        assert_eq!(
            selections_of(&col("posts.title"), &writers, "summary_0_custom_writers").len(),
            1
        );
        let first = Summarizer::<String>::into_summary(
            CustomSummary::<String>::new("first_title", col("posts.title").min()).label("First"),
        );
        assert_eq!(
            serde_json::to_value(first.to_schema()).unwrap(),
            json!({ "kind": "custom", "label": "First", "name": "first_title", "plain": true })
        );
    }

    #[test]
    #[should_panic(expected = "the custom summary `Writers`: a summary's name is a lowercase identifier")]
    fn a_custom_summary_refuses_a_name_that_isnt_an_identifier() {
        let _ = CustomSummary::<i64>::new("Writers", col("posts.user_id").count_distinct());
    }

    #[test]
    #[should_panic(expected = "the locale of the Average summary: \"en_US_US\" isn't a BCP 47 language tag")]
    fn a_summary_refuses_a_locale_that_isnt_a_language_tag() {
        let _ = Average::new().locale("en_US_US");
    }

    #[test]
    fn a_selection_reads_an_exact_average_from_its_sum_and_count() {
        let summary = Summarizer::<Decimal>::into_summary(Average::new());
        assert_eq!(selections_of(&col("posts.fee"), &summary, "summary_0_average").len(), 2);
        let summary = Summarizer::<f64>::into_summary(Average::new());
        assert_eq!(
            selections_of(&col("posts.rating"), &summary, "summary_0_average").len(),
            1
        );
        let summary = Summarizer::<civil::Date>::into_summary(Range::new());
        assert_eq!(
            selections_of(&col("posts.expires_on"), &summary, "summary_0_range").len(),
            2
        );
    }
}
