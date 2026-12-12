//! The summaries of a table's columns: a [`Sum`], an [`Average`], a [`Count`] or a [`Range`] of a
//! column's values, which the list computes in one query over the records of its page, over all
//! the records that its search, filters and tab match, and over each group's records.

use laravel::db::{Builder, Expr, Row, Selection, col};
use laravel::model::Model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil};
use serde_json::{Value, json};

use super::Table;
use crate::form::to_wire;
use crate::i18n::{Label, tag_problem};
use crate::resource::TableQuery;
use crate::schema::{self, SummaryKind, props::ColumnSummaries};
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
}

/// How a summary's value is read.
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

    pub(crate) fn to_schema(&self) -> schema::Summarizer {
        schema::Summarizer {
            kind: self.kind,
            label: self.label.as_ref().map(Label::text),
            locale: self.locale.clone(),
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
            /// When `locale` isn't a BCP 47 language tag, such as `"vi_VN"`, so that the panel fails
            /// to boot.
            #[track_caller]
            pub fn locale(mut self, locale: &str) -> Self {
                if let Some(problem) = tag_problem(locale) {
                    panic!("the locale of the {} summary: {problem}", stringify!($name));
                }
                self.locale = Some(locale.to_owned());
                self
            }

            fn summary(self, kind: SummaryKind, values: Values) -> Summary {
                Summary {
                    kind,
                    values,
                    label: self.label,
                    locale: self.locale,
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
    /// column's is divided exactly and rounded half-even to the column's scale.
    Average
);
summarizer!(
    /// How many records have a value of the column.
    Count
);
summarizer!(
    /// The smallest and the largest value of a column of numbers, text, dates or moments.
    Range
);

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
        self.summary(SummaryKind::Count, Values::Count)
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

impl<M: 'static> Table<M> {
    /// Whether a column that the table shows summarizes its values.
    pub fn has_summaries(&self) -> bool {
        self.shown_columns().any(|column| !column.summaries().is_empty())
    }

    /// The values of the summaries of the columns that the table shows, over `records`, by column
    /// name and then by kind, in one query. A column that `visible_for` withholds from the user
    /// isn't summarized for them.
    pub async fn summarize(&self, records: Builder<M>) -> laravel::Result<ColumnSummaries>
    where
        M: Model,
    {
        let columns: Vec<(&str, &[Summary])> = self
            .shown_columns()
            .filter(|column| !column.summaries().is_empty())
            .map(|column| (column.column().name(), column.summaries()))
            .collect();
        summarize(records, &columns).await
    }

    /// The column of `query`'s group when the list summarizes each group's records: a group by a
    /// column's values, rather than by the day of a moment, which falls in the panel's time zone.
    pub fn summarized_group(&self, query: &TableQuery) -> Option<&'static str> {
        let order = self.group_order(query)?;
        let by_value = self
            .groups
            .iter()
            .any(|group| group.name() == order.column && !group.to_schema().date);
        (self.has_summaries() && by_value).then_some(order.column)
    }
}

/// The values of the summaries of `columns`, each a model column's name with its summaries, over
/// `records`, in one query.
pub(crate) async fn summarize<M: Model>(
    records: Builder<M>,
    columns: &[(&str, &[Summary])],
) -> laravel::Result<ColumnSummaries> {
    let table = M::META.table;
    let mut selections: Vec<Selection> = Vec::new();
    for (index, (name, summaries)) in columns.iter().enumerate() {
        let column = col(format!("{table}.{name}"));
        for summary in summaries.iter() {
            selections.extend(selections_of(&column, summary, &alias(index, summary.kind)));
        }
    }
    if selections.is_empty() {
        return Ok(ColumnSummaries::new());
    }
    // A model query selects the model's columns alone: `select_column` makes it one that selects
    // the aggregates instead.
    let row = records
        .unordered()
        .select_column(col(format!("{table}.{}", M::META.key.name())))
        .select(selections)
        .into_query()
        .select_one()
        .await?;
    let Some(row) = row else {
        return Ok(ColumnSummaries::new());
    };
    let mut values = ColumnSummaries::new();
    for (index, (name, summaries)) in columns.iter().enumerate() {
        let column = values.entry((*name).to_owned()).or_default();
        for summary in summaries.iter() {
            let value = read(&row, summary, &alias(index, summary.kind))?;
            column.insert(summary.kind.as_str().to_owned(), value);
        }
    }
    Ok(values)
}

/// The name that the query selects a column's summary of `kind` under, which the column's place
/// among the summarized columns tells apart from another's.
fn alias(column: usize, kind: SummaryKind) -> String {
    format!("summary_{column}_{}", kind.as_str())
}

/// What the query selects for `summary` of `column`.
fn selections_of(column: &Expr, summary: &Summary, alias: &str) -> Vec<Selection> {
    match (summary.kind, summary.values) {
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

/// The value of `summary` in `row`, as the browser receives it.
fn read(row: &Row, summary: &Summary, alias: &str) -> laravel::Result<Value> {
    Ok(match (summary.kind, summary.values) {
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
        (SummaryKind::Sum | SummaryKind::Range, _) => Value::Null,
    })
}

/// The smallest or the largest value of a range, under `alias` in `row`, as the records carry such
/// a value.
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
    #[should_panic(expected = "the locale of the Average summary: \"vi_VN\" isn't a BCP 47 language tag")]
    fn a_summary_refuses_a_locale_that_isnt_a_language_tag() {
        let _ = Average::new().locale("vi_VN");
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
