use std::borrow::Cow;
use std::marker::PhantomData;

use laravel::db::{AssertSqlSafe, Builder, Condition, Decode, Driver, Expr, Row, col};
use laravel::model::Model;
use laravel::numeric::Decimal;
use laravel::time::tz::{Offset, TimeZone};
use laravel::time::{Span, Timestamp, ToSpan, Weekday, ZonedDateTime, civil};
use serde::Serialize;
use serde_json::Value;

use super::stats::{ListLink, ListUrl};
use super::{Context, Stat, Widget};
use crate::form::to_wire;
use crate::i18n::{self, Label};
use crate::model_column::{DateTime, HasKey, HasQuery, KeyOf, ModelColumn, Text};
use crate::resource::ModelQuery;
use crate::resource::{BoxFuture, Labels};
use crate::schema::{Interval, StatComparison, StatRange};
use crate::{HasOptions, ModelResource};

/// A column type that a [`Stat`], a [`Trend`] or a [`Partition`] can add up, average, or take the
/// smallest or largest value of: an integer, a float or a `Decimal`, or an `Option` of one.
#[diagnostic::on_unimplemented(
    message = "a stat or a trend can't add up a column of type `{Self}`",
    label = "this column isn't a number",
    note = "`sum`, `avg`, `min` and `max` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `count` counts the rows of the query"
)]
pub trait Summable {
    /// The kind of number that the column's sum, smallest and largest value are.
    const NUMBER: Number;
}

macro_rules! summable {
    ($($ty:ty => $number:ident),*) => {
        $(impl Summable for $ty {
            const NUMBER: Number = Number::$number;
        })*
    };
}

summable!(
    i8 => Integer, i16 => Integer, i32 => Integer, i64 => Integer,
    u8 => Integer, u16 => Integer, u32 => Integer, u64 => Integer, usize => Integer,
    f32 => Float, f64 => Float, Decimal => Decimal
);

impl<T: Summable> Summable for Option<T> {
    const NUMBER: Number = T::NUMBER;
}

/// The kind of number an aggregate's value is, which says how the database's value is read and
/// how the browser receives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Number {
    /// A whole number, read exactly whatever its size, and sent as a number, or as text past what
    /// a JavaScript number holds exactly (D1).
    Integer,
    /// A float.
    Float,
    /// An exact decimal, sent as its text, such as `"1250.50"`.
    Decimal,
}

impl Number {
    /// The JSON that the browser receives for `value`, an integer or a decimal read from the
    /// database, or `null` for none.
    pub fn to_json(self, value: Option<Decimal>) -> Value {
        match value {
            None => Value::Null,
            Some(value) if self == Self::Integer => match value.to_i64() {
                Some(whole) => to_wire(whole.into()),
                None => Value::String(value.to_string()),
            },
            Some(value) => Value::String(value.to_string()),
        }
    }
}

/// What an aggregate computes over the rows of a query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Function {
    /// How many rows there are.
    Count,
    /// The sum of the column.
    Sum,
    /// The average of the column.
    Avg,
    /// The smallest value of the column.
    Min,
    /// The largest value of the column.
    Max,
}

/// An aggregate of a model's column, which [`Aggregates`] runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Aggregate {
    /// What it computes.
    pub function: Function,
    /// The column it computes over, or `*` for a count.
    pub column: &'static str,
    /// The kind of number its value is: an integer for a count, a float for an average but a
    /// `Decimal` one, and the column's own kind for a sum, a smallest or a largest value.
    pub number: Number,
}

impl Function {
    // Its name in a screen's part and a tool's arguments.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Count => "count",
            Self::Sum => "sum",
            Self::Avg => "avg",
            Self::Min => "min",
            Self::Max => "max",
        }
    }
}

impl Aggregate {
    pub(crate) fn count() -> Self {
        Self {
            function: Function::Count,
            column: "*",
            number: Number::Integer,
        }
    }

    pub(crate) fn of<M, C>(function: Function, column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        Self::over(function, column.name(), <C::Value as Summable>::NUMBER)
    }

    // `function` over the number column `column`, whose numbers are of the kind `number`.
    pub(crate) fn over(function: Function, column: &'static str, number: Number) -> Self {
        Self {
            function,
            column,
            number: match (function, number) {
                (Function::Avg, Number::Decimal) => Number::Decimal,
                (Function::Avg, _) => Number::Float,
                (_, number) => number,
            },
        }
    }
}

/// The rows of a [`Trend`]'s bucket, as [`Aggregates::trend`] reads them.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TrendRow {
    /// The bucket's start on the reader's clock.
    pub start: civil::DateTime,
    /// The aggregate's value over the bucket's rows.
    pub value: f64,
    /// How many of the bucket's rows have a value, which weighs an average when a week adds up
    /// its days.
    pub count: f64,
    /// The exact sum of the bucket's values when the trend averages a `Decimal` column, which a
    /// week adds up with its other days' before it divides by their count; `None` otherwise.
    pub sum: Option<Decimal>,
}

/// The related model's column that labels a [`Partition`]'s groups, as
/// [`Aggregates::partition`] joins it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PartitionLabels {
    /// The related model's table.
    pub table: &'static str,
    /// The related model's key, which the partition's column holds.
    pub key: &'static str,
    /// The column whose value labels each group.
    pub column: &'static str,
}

/// The dates that an aggregate's rows fall within: their `date` column is at `from` or later, and
/// before `to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Within {
    /// The date column.
    pub date: &'static str,
    /// The first moment.
    pub from: Moment,
    /// The moment after the last, which no row reaches.
    pub to: Moment,
}

/// A moment as a date column holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Moment {
    /// In a timestamp column.
    Timestamp(Timestamp),
    /// In a date and time column, by the clock of the panel's time zone.
    DateTime(civil::DateTime),
    /// In a date column, the first day of the panel's time zone that starts no earlier.
    Date(civil::Date),
}

/// How a date column holds a moment, which [`Moment::of`] gives by the column's type.
pub(crate) type Held = fn(&ZonedDateTime) -> laravel::Result<Moment>;

impl Moment {
    pub(crate) fn of<D: DateTime>(at: &ZonedDateTime) -> laravel::Result<Self> {
        Ok(match (D::WITHOUT_TIME, D::WITHOUT_TIMEZONE) {
            (true, _) if at.start_of_day()? == *at => Self::Date(at.date()),
            (true, _) => Self::Date(at.date().tomorrow()?),
            (false, true) => Self::DateTime(at.datetime()),
            (false, false) => Self::Timestamp(at.timestamp()),
        })
    }
}

/// The buckets that a [`Trend`] reads its rows by.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Buckets {
    /// The rows of the trend's range.
    pub within: Within,
    /// How long each bucket spans, never [`Interval::Week`], whose buckets Halogen adds up from their
    /// days.
    pub interval: Interval,
    /// The stretches of the range, in their order, by whose offset from UTC the date column is
    /// bucketed. There is none for a column without a time zone, whose value is on the reader's clock.
    pub stretches: Vec<Stretch>,
}

/// A stretch of a trend's range over which the reader's clock keeps its offset from UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Stretch {
    /// The moment after its last.
    pub until: Timestamp,
    /// How many seconds the clock is ahead of UTC.
    pub offset: i32,
}

/// A model whose queries Halogen's stats, trends and partitions aggregate. Every
/// `laravel::model::Model` implements it, and a test may implement it for a stand-in model.
pub trait Aggregates: HasQuery {
    /// The model's name, such as `BlogPost`, which labels a count.
    fn model_name() -> &'static str;

    /// The model's table, which a partition by one of its keys joins.
    fn table() -> &'static str;

    /// The model's key column.
    fn key() -> &'static str;

    /// The value of `aggregate` over `query`'s rows, of those `within` its dates when it is set: a
    /// number, or `null` when there is no row to add up.
    fn aggregate(query: Self::Query, aggregate: Aggregate, within: Option<Within>) -> BoxFuture<'static, Value>;

    /// The value of `aggregate` over `query`'s rows per bucket of `buckets`: each bucket that has a
    /// row, by its start on the reader's clock.
    fn trend(query: Self::Query, aggregate: Aggregate, buckets: Buckets) -> BoxFuture<'static, Vec<TrendRow>>;

    /// The value of `aggregate` over `query`'s rows per value of their `column`, a key of the related
    /// model that `labels` names, as one `GROUP BY` that joins the related model: each group's key,
    /// which `key` reads, its label and its value, in the order of the labels. A row without a related
    /// record is left out.
    fn partition(
        query: Self::Query,
        aggregate: Aggregate,
        column: &'static str,
        key: fn(&Row, usize) -> laravel::Result<Value>,
        labels: PartitionLabels,
    ) -> BoxFuture<'static, Vec<(Value, String, f64)>>;

    /// The value of `aggregate` over `query`'s rows per value of their `column`, as one `GROUP BY`:
    /// each value that the rows hold, as a `K` that reads `null` (an `Option`), in no order.
    fn group<K: Decode + Send + 'static>(
        query: Self::Query,
        aggregate: Aggregate,
        column: &'static str,
    ) -> BoxFuture<'static, Vec<GroupRow<K>>>;
}

/// The rows that hold one value of a column, as [`Aggregates::group`] reads them.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct GroupRow<K> {
    /// The column's value.
    pub key: K,
    /// The aggregate's value over the rows.
    pub value: f64,
    /// How many of the rows have a value, which weighs an average when groups add up.
    pub count: f64,
    /// The exact sum of the rows' values when the aggregate averages a `Decimal` column, which groups
    /// add up before they divide by their count; `None` otherwise.
    pub sum: Option<Decimal>,
}

/// A query whose rows a [`Stat`] aggregates, which names its model, so that `Stat::of(Post::query())`
/// knows the model it counts: laravel-rust's `Builder<M>` of every model `M`, or a test's stand-in
/// query.
pub trait AggregateQuery: Send + Sized + 'static {
    /// The model whose rows the query reads.
    type Model: Aggregates + HasQuery<Query = Self>;
}

impl<M: Model> AggregateQuery for Builder<M> {
    type Model = M;
}

impl<M: Model> Aggregates for M {
    fn model_name() -> &'static str {
        M::META.name
    }

    fn table() -> &'static str {
        M::META.table
    }

    fn key() -> &'static str {
        M::META.key.name()
    }

    fn aggregate(query: Builder<M>, aggregate: Aggregate, within: Option<Within>) -> BoxFuture<'static, Value> {
        let table = M::META.table;
        if is_exact_average(aggregate) {
            let column = col(format!("{table}.{}", aggregate.column));
            let rows = dated(table, query, within).unordered().select_column(column.clone());
            return Box::pin(async move { Ok(aggregate.number.to_json(exact_average(rows, column).await?)) });
        }
        aggregate_rows(table, dated(table, query, within), aggregate)
    }

    fn trend(query: Builder<M>, aggregate: Aggregate, buckets: Buckets) -> BoxFuture<'static, Vec<TrendRow>> {
        let (table, connection) = (M::META.table, M::META.connection);
        Box::pin(async move {
            let trended = Trended {
                table,
                aggregate,
                buckets,
                driver: driver_of(connection)?,
            };
            let query = query.unordered().filter(trended.within()).select_column(trended.date());
            let rows = trended.select(query, None).into_query().select().await?;
            rows.iter().map(|row| trended.row(row, 0)).collect()
        })
    }

    fn partition(
        query: Builder<M>,
        aggregate: Aggregate,
        column: &'static str,
        key: fn(&Row, usize) -> laravel::Result<Value>,
        labels: PartitionLabels,
    ) -> BoxFuture<'static, Vec<(Value, String, f64)>> {
        let table = M::META.table;
        let held = col(format!("{table}.{column}"));
        let label = col(format!("{}.{}", labels.table, labels.column));
        let related = col(format!("{}.{}", labels.table, labels.key));
        let (value, count) = measured(table, aggregate);
        Box::pin(async move {
            let rows = query
                .unordered()
                .select_column(held.clone())
                .join(labels.table, related.eq(held.clone()))
                .select((
                    held.clone().alias("key"),
                    label.clone().alias("label"),
                    value.alias("aggregate"),
                    count.alias("rows"),
                ))
                .group_by([held, label.clone()])
                .order_by(label.asc())
                .into_query()
                .select()
                .await?;
            rows.iter()
                .map(|row| {
                    let label = row.try_get::<Option<String>>(1)?.unwrap_or_default();
                    let count = row.try_get::<Option<i64>>(3)?.unwrap_or_default();
                    let (value, _) = read_measure(row, 2, aggregate, count)?;
                    Ok((key(row, 0)?, label, value))
                })
                .collect()
        })
    }

    fn group<K: Decode + Send + 'static>(
        query: Builder<M>,
        aggregate: Aggregate,
        column: &'static str,
    ) -> BoxFuture<'static, Vec<GroupRow<K>>> {
        grouped(query, aggregate, column, K::decode)
    }
}

// What an aggregate of a bucket or a group selects: its value, and the count of the rows that have one.
fn measured(table: &str, aggregate: Aggregate) -> (Expr, Expr) {
    let target = col(format!("{table}.{}", aggregate.column));
    match aggregate.function {
        Function::Count => (col("*").count(), col("*").count()),
        Function::Sum => (target.clone().sum(), target.count()),
        Function::Avg if is_exact_average(aggregate) => (target.clone().sum(), target.count()),
        Function::Avg => (target.clone().avg(), target.count()),
        Function::Min => (target.clone().min(), target.count()),
        Function::Max => (target.clone().max(), target.count()),
    }
}

// The rows of each value of `column`, which `key` reads, so that a column named at run time groups by the same query as
// a typed one.
pub(crate) fn grouped<M: Model, K: Send + 'static>(
    query: Builder<M>,
    aggregate: Aggregate,
    column: &'static str,
    key: fn(&Row, usize) -> laravel::Result<K>,
) -> BoxFuture<'static, Vec<GroupRow<K>>> {
    let table = M::META.table;
    let column = col(format!("{table}.{column}"));
    let (value, count) = measured(table, aggregate);
    Box::pin(async move {
        let rows = query
            .unordered()
            .select_column(column.clone())
            .select((
                column.clone().alias("key"),
                value.alias("aggregate"),
                count.alias("rows"),
            ))
            .group_by([column])
            .into_query()
            .select()
            .await?;
        rows.iter()
            .map(|row| {
                let count = row.try_get::<Option<i64>>(2)?.unwrap_or_default();
                let (value, sum) = read_measure(row, 1, aggregate, count)?;
                Ok(GroupRow {
                    key: key(row, 0)?,
                    value,
                    count: count as f64,
                    sum,
                })
            })
            .collect()
    })
}

fn dated<Q>(table: &str, query: Builder<Q>, within: Option<Within>) -> Builder<Q> {
    match within {
        Some(within) => query.filter(falls(table, within)),
        None => query,
    }
}

fn falls(table: &str, Within { date, from, to }: Within) -> Condition {
    let date = col(format!("{table}.{date}"));
    let since = match from {
        Moment::Timestamp(from) => date.clone().ge(from),
        Moment::DateTime(from) => date.clone().ge(from),
        Moment::Date(from) => date.clone().ge(from),
    };
    let before = match to {
        Moment::Timestamp(to) => date.lt(to),
        Moment::DateTime(to) => date.lt(to),
        Moment::Date(to) => date.lt(to),
    };
    since & before
}

// laravel-rust's `avg` casts to a float, which holds about 15 significant digits of an amount.
fn is_exact_average(aggregate: Aggregate) -> bool {
    aggregate.function == Function::Avg && aggregate.number == Number::Decimal
}

// SQLite stores a decimal as an integer or a float, so there the scale is the stored values'. None without a value, so
// that no division is by zero.
pub(crate) fn decimal_average(sum: Option<Decimal>, count: i64) -> Option<Decimal> {
    let sum = sum.filter(|_| count > 0)?;
    let scale = sum.fractional_digit_count().max(0);
    Some((&sum / Decimal::from(count)).round(scale))
}

async fn exact_average(query: Builder, column: Expr) -> laravel::Result<Option<Decimal>> {
    let row: Option<(Option<Decimal>, Option<i64>)> = query
        .select((column.clone().sum().alias("total"), column.count().alias("rows")))
        .first()
        .await?;
    Ok(row.and_then(|(sum, count)| decimal_average(sum, count.unwrap_or_default())))
}

fn to_f64(value: Option<Decimal>) -> f64 {
    value.and_then(|value| value.to_f64()).unwrap_or_default()
}

fn aggregate_rows<Q: 'static>(table: &str, query: Builder<Q>, aggregate: Aggregate) -> BoxFuture<'static, Value> {
    let column = col(format!("{table}.{}", aggregate.column));
    // Whole numbers and decimals read as a `Decimal`, which holds the sum of `u64`s and the digits of
    // a `DECIMAL` exactly on every driver.
    Box::pin(async move {
        let number = aggregate.number;
        let value = match (aggregate.function, number) {
            (Function::Count, _) => serde_json::to_value(query.count().await?)?,
            (Function::Avg, _) => serde_json::to_value(query.avg(column).await?)?,
            (Function::Sum, Number::Float) => serde_json::to_value(query.sum::<f64>(column).await?)?,
            (Function::Min, Number::Float) => serde_json::to_value(query.min::<f64>(column).await?)?,
            (Function::Max, Number::Float) => serde_json::to_value(query.max::<f64>(column).await?)?,
            (Function::Sum, _) => number.to_json(query.sum::<Decimal>(column).await?),
            (Function::Min, _) => number.to_json(query.min::<Decimal>(column).await?),
            (Function::Max, _) => number.to_json(query.max::<Decimal>(column).await?),
        };
        Ok(value)
    })
}

// `Expr` reads a date's calendar parts alone, so the driver's own function reads a time's.
fn hour(driver: Driver, at: Expr) -> Expr {
    laravel::db::expr(match driver {
        Driver::Postgres => laravel::db::raw!("extract(hour from {at})::integer"),
        Driver::MySql | Driver::MariaDb => laravel::db::raw!("hour({at})"),
        Driver::Sqlite => laravel::db::raw!("cast(strftime('%H', {at}) as integer)"),
    })
}

fn minute(driver: Driver, at: Expr) -> Expr {
    laravel::db::expr(match driver {
        Driver::Postgres => laravel::db::raw!("extract(minute from {at})::integer"),
        Driver::MySql | Driver::MariaDb => laravel::db::raw!("minute({at})"),
        Driver::Sqlite => laravel::db::raw!("cast(strftime('%M', {at}) as integer)"),
    })
}

// What `date` shows on the clock that `stretches` describe. An offset for each stretch reads alike on every engine, where
// SQLite knows no zone by its name and MySQL only those that its server has loaded.
fn on_clock(driver: Driver, date: Expr, stretches: &[Stretch]) -> Expr {
    let Some((last, earlier)) = stretches.split_last() else {
        return date;
    };
    let seconds = |stretch: &Stretch| {
        let offset = stretch.offset;
        let sql = match driver {
            Driver::Postgres => format!("interval '{offset} seconds'"),
            Driver::MySql | Driver::MariaDb => offset.to_string(),
            Driver::Sqlite => format!("'{offset} seconds'"),
        };
        laravel::db::expr(laravel::db::raw!(AssertSqlSafe(sql)))
    };
    let offset = earlier.iter().rev().fold(seconds(last), |later, stretch| {
        let (date, until, offset) = (date.clone(), stretch.until, seconds(stretch));
        laravel::db::expr(laravel::db::raw!(
            "case when {date} < {until} then {offset} else {later} end"
        ))
    });
    laravel::db::expr(match driver {
        Driver::Postgres => laravel::db::raw!("({date} + {offset})"),
        Driver::MySql | Driver::MariaDb => laravel::db::raw!("({date} + interval ({offset}) second)"),
        Driver::Sqlite => laravel::db::raw!("datetime({date}, {offset})"),
    })
}

fn driver_of(connection: Option<&'static str>) -> laravel::Result<Driver> {
    Ok(match connection {
        Some(name) => laravel::db::connection(name)?,
        None => laravel::db::default_connection()?,
    }
    .driver())
}

// An aggregate of a table's rows per bucket of their date column, as a trend's queries select it.
struct Trended {
    table: &'static str,
    aggregate: Aggregate,
    buckets: Buckets,
    driver: Driver,
}

impl Trended {
    fn date(&self) -> Expr {
        col(format!("{}.{}", self.table, self.buckets.within.date))
    }

    fn within(&self) -> Condition {
        falls(self.table, self.buckets.within)
    }

    // What the rows of a bucket share, which `row` reads back.
    fn parts(&self) -> Vec<Expr> {
        let at = on_clock(self.driver, self.date(), &self.buckets.stretches);
        match self.buckets.interval {
            Interval::Minute => vec![
                at.clone().date(),
                hour(self.driver, at.clone()),
                minute(self.driver, at),
            ],
            Interval::Hour => vec![at.clone().date(), hour(self.driver, at)],
            Interval::Day | Interval::Week => vec![at.date()],
            Interval::Month => vec![at.clone().year(), at.month()],
            Interval::Year => vec![at.year()],
        }
    }

    // `query`'s buckets: `of`, which tells several queries of one statement apart, then the bucket's parts, the
    // aggregate's value and its count of rows. PostgreSQL takes a part that binds a moment twice for two, so the rows
    // group by its name.
    fn select(&self, query: Builder, of: Option<Expr>) -> Builder {
        let parts = self.parts();
        let names: Vec<_> = (0..parts.len()).map(|index| format!("part_{index}")).collect();
        let (value, count) = measured(self.table, self.aggregate);
        let selected: Vec<_> = of
            .map(|of| of.alias("record"))
            .into_iter()
            .chain(
                parts
                    .into_iter()
                    .zip(&names)
                    .map(|(part, name)| part.alias(name.clone())),
            )
            .chain([value.alias("aggregate"), count.alias("rows")])
            .collect();
        query.select(selected).group_by(names)
    }

    // The bucket whose parts start at the column `at` of `row`.
    fn row(&self, row: &Row, at: usize) -> laravel::Result<TrendRow> {
        let start = match self.buckets.interval {
            Interval::Minute => {
                let (hour, minute) = (row.try_get::<i64>(at + 1)?, row.try_get::<i64>(at + 2)?);
                row.try_get::<civil::Date>(at)?
                    .at(hour.try_into()?, minute.try_into()?, 0, 0)
            }
            Interval::Hour => row
                .try_get::<civil::Date>(at)?
                .at(row.try_get::<i64>(at + 1)?.try_into()?, 0, 0, 0),
            Interval::Day | Interval::Week => row.try_get::<civil::Date>(at)?.at(0, 0, 0, 0),
            Interval::Month => {
                let (year, month) = (row.try_get::<i64>(at)?, row.try_get::<i64>(at + 1)?);
                civil::Date::new(year.try_into()?, month.try_into()?, 1)?.at(0, 0, 0, 0)
            }
            Interval::Year => civil::Date::new(row.try_get::<i64>(at)?.try_into()?, 1, 1)?.at(0, 0, 0, 0),
        };
        let value = at + self.parts().len();
        let count = row.try_get::<Option<i64>>(value + 1)?.unwrap_or_default();
        let (value, sum) = read_measure(row, value, self.aggregate, count)?;
        Ok(TrendRow {
            start,
            value,
            count: count as f64,
            sum,
        })
    }
}

// The value that `measured` selected into the column `at` of `row`, with the exact sum of a `Decimal` average.
fn read_measure(row: &Row, at: usize, aggregate: Aggregate, count: i64) -> laravel::Result<(f64, Option<Decimal>)> {
    Ok(match aggregate.number {
        Number::Float => (row.try_get::<Option<f64>>(at)?.unwrap_or_default(), None),
        Number::Integer | Number::Decimal => {
            let value = row.try_get::<Option<Decimal>>(at)?;
            if is_exact_average(aggregate) {
                (
                    to_f64(decimal_average(value.clone(), count)),
                    Some(value.unwrap_or_default()),
                )
            } else {
                (to_f64(value), None)
            }
        }
    })
}

/// The rows that a [`Trends`] reads: those of the model whose table is `table`, on its `connection`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TrendTable {
    pub(crate) table: &'static str,
    pub(crate) connection: Option<&'static str>,
}

/// The last buckets of an aggregate over each of several queries of one table.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Trends {
    pub(crate) aggregate: Aggregate,
    pub(crate) date: &'static str,
    pub(crate) moment: Held,
    pub(crate) interval: Interval,
    pub(crate) last: u32,
}

// SQLite takes at most 500 queries in a compound one.
const TREND_QUERIES: usize = 500;

impl Trends {
    /// The values of each of `queries`, in their order, which one statement reads for each `TREND_QUERIES` of them.
    pub(crate) async fn of(self, table: TrendTable, queries: Vec<ModelQuery>) -> laravel::Result<Vec<Vec<f64>>> {
        let calendar = Calendar {
            interval: self.interval,
            week_start: Weekday::Monday,
        };
        let span = calendar.span(Range::Last(self.last.max(1)), self.date, self.moment)?;
        let trended = Trended {
            table: table.table,
            aggregate: self.aggregate,
            buckets: span.buckets(),
            driver: driver_of(table.connection)?,
        };
        let mut trends = Vec::with_capacity(queries.len());
        let mut queries = queries.into_iter().peekable();
        while queries.peek().is_some() {
            let chunk: Vec<Builder> = queries
                .by_ref()
                .take(TREND_QUERIES)
                .enumerate()
                .map(|(index, query)| {
                    let query = query.unordered().filter(trended.within()).select_column(trended.date());
                    trended.select(query, Some(position(trended.driver, index)))
                })
                .collect();
            let mut rows: Vec<Vec<TrendRow>> = vec![Vec::new(); chunk.len()];
            for row in &laravel::db::union_all(chunk).into_query().select().await? {
                let index = usize::try_from(row.try_get::<i64>(0)?)?;
                rows[index].push(trended.row(row, 1)?);
            }
            for rows in rows {
                let filled = span.fill(self.aggregate.function, &rows)?;
                trends.push(filled.into_iter().map(|value| value.aggregate).collect());
            }
        }
        Ok(trends)
    }
}

// A number written into the statement, since a value bound into a selection has no type of its own.
fn position(driver: Driver, index: usize) -> Expr {
    let sql = match driver {
        Driver::Postgres => format!("{index}::bigint"),
        Driver::MySql | Driver::MariaDb | Driver::Sqlite => index.to_string(),
    };
    laravel::db::expr(laravel::db::raw!(AssertSqlSafe(sql)))
}

/// The aggregates of a query's rows that a [`Stat`] shows, which [`Stat::of`] starts: its label,
/// comparison and ranges, then the aggregate as the terminal call, which runs it:
/// `Stat::of(Order::query()).label("Revenue").sum(Order::total).await?`.
#[must_use = "a stat runs at its terminal call: `count`, `sum`, `avg`, `min` or `max`"]
pub struct StatAggregate<M: HasQuery> {
    query: M::Query,
    label: Option<String>,
    comparison: Option<Comparison<M>>,
    ranges: Option<Ranges>,
}

impl<M: HasQuery> std::fmt::Debug for StatAggregate<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StatAggregate")
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

struct Comparison<M: HasQuery> {
    date: &'static str,
    moment: Held,
    covers: Covers,
    copy: fn(&M::Query) -> M::Query,
}

/// What a compared stat covers: a range up to now, or the days from one to another, both included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Covers {
    Range(StatRange),
    Days(civil::Date, civil::Date),
}

struct Ranges {
    offered: Vec<StatRange>,
    picked: Option<StatRange>,
}

impl Stat {
    /// The aggregates of `query`'s rows, such as all of a model's, `Order::query()`, or those of
    /// the user's scope, [`Context::scope`](super::Context::scope), which a terminal call computes:
    /// `Stat::of(query).count()`.
    pub fn of<Q: AggregateQuery>(query: Q) -> StatAggregate<Q::Model> {
        StatAggregate {
            query,
            label: None,
            comparison: None,
            ranges: None,
        }
    }
}

impl<M: Aggregates> StatAggregate<M> {
    /// The stat's label in the request's locale, which defaults to the
    /// column's name, or for a count, the model's in plural.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = Some(label.into().text());
        self
    }

    /// Aggregates the records whose `date` falls within the last `days`, and compares the value with
    /// the same aggregate over the `days` before them, which the stat shows as "+12% vs the previous
    /// 30 days".
    pub fn compare_previous<D>(mut self, date: D, days: u32) -> Self
    where
        D: ModelColumn<M>,
        D::Value: DateTime,
        M::Query: Clone,
    {
        self.comparison = Some(Comparison {
            date: date.name(),
            moment: Moment::of::<D::Value>,
            covers: Covers::Range(StatRange::days(days.max(1))),
            copy: Clone::clone,
        });
        self
    }

    /// Aggregates the records dated on the days between `from` and `to`, both included, and compares
    /// the value with the same aggregate over as many days before them, as
    /// [`compare_previous`](Self::compare_previous) does. They are the days that
    /// [`Trend::between`] takes, such as those of a dashboard's filter, in the time zone that the page
    /// shows its dates in. While the last day is today or later, both values stop at the current time,
    /// so that a day in progress compares with the same part of an earlier one.
    pub fn compare_between<D>(mut self, date: D, from: civil::Date, to: civil::Date) -> Self
    where
        D: ModelColumn<M>,
        D::Value: DateTime,
        M::Query: Clone,
    {
        self.comparison = Some(Comparison {
            date: date.name(),
            moment: Moment::of::<D::Value>,
            covers: Covers::Days(from, to),
            copy: Clone::clone,
        });
        self
    }

    /// Lets the viewer pick the range that the stat covers from `ranges`, in the order of its
    /// picker, which reloads the widget with `{widget}[range]=7d`. The comparison of
    /// [`compare_previous`](Self::compare_previous) follows the pick, and its days are the range
    /// until the viewer picks one, so they are one of `ranges`. The stats of one overview that offer
    /// ranges share the pick. A month, a quarter and a year start in the panel's
    /// [time zone](crate::Panel::timezone).
    ///
    /// ```ignore
    /// Stat::of(Subscriber::query())
    ///     .compare_previous(Subscriber::created_at, 30)
    ///     .ranges(context, [StatRange::days(7), StatRange::days(30), StatRange::MonthToDate])
    ///     .count()
    ///     .await?
    /// ```
    pub fn ranges<W: Widget + ?Sized>(
        mut self,
        context: &Context<'_, W>,
        ranges: impl IntoIterator<Item = StatRange>,
    ) -> Self {
        let mut offered = Vec::new();
        for range in ranges {
            if !offered.contains(&range) {
                offered.push(range);
            }
        }
        let picked = context
            .query_value("range")
            .and_then(|range| range.parse().ok())
            .filter(|range| offered.contains(range));
        self.ranges = Some(Ranges { offered, picked });
        self
    }

    /// The number of the query's rows, labelled with the model's name in plural unless
    /// [`label`](Self::label) sets another, as its resource's navigation item is: "Blog Posts" for
    /// `BlogPost`.
    pub fn count(self) -> BoxFuture<'static, Stat> {
        let label = Labels::new(M::model_name()).navigation_label.text();
        self.run(Aggregate::count(), label)
    }

    /// The sum of `column` over the query's rows, `0` when there are none, as Laravel's `sum`.
    pub fn sum<C>(self, column: C) -> BoxFuture<'static, Stat>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        self.run_over(Function::Sum, column)
    }

    /// The average of `column` over the query's rows: a float, but a `Decimal` column's is divided
    /// exactly and rounded to the column's scale, a tie away from zero, and sent as text.
    pub fn avg<C>(self, column: C) -> BoxFuture<'static, Stat>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        self.run_over(Function::Avg, column)
    }

    /// The smallest value of `column` among the query's rows.
    pub fn min<C>(self, column: C) -> BoxFuture<'static, Stat>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        self.run_over(Function::Min, column)
    }

    /// The largest value of `column` among the query's rows.
    pub fn max<C>(self, column: C) -> BoxFuture<'static, Stat>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        self.run_over(Function::Max, column)
    }

    fn run_over<C>(self, function: Function, column: C) -> BoxFuture<'static, Stat>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        let label = Label::attribute(column.name()).text();
        self.run(Aggregate::of(function, column), label)
    }

    fn run(self, aggregate: Aggregate, label: String) -> BoxFuture<'static, Stat> {
        let Self {
            query,
            label: set,
            comparison,
            ranges,
        } = self;
        let label = set.unwrap_or(label);
        Box::pin(async move {
            let Some(Comparison {
                date,
                moment,
                covers,
                copy,
            }) = comparison
            else {
                if ranges.is_some() {
                    return Err(laravel::Error::msg(format!(
                        "the `{label}` stat offers ranges of the date that `compare_previous` names: give it one"
                    )));
                }
                let value = M::aggregate(query, aggregate, None).await?;
                return Ok(stat(label, zero_for_no_sum(aggregate, value)));
            };
            let (covers, picked) = match (covers, ranges) {
                (covers, None) => (covers, None),
                (Covers::Days(..), Some(_)) => {
                    return Err(laravel::Error::msg(format!(
                        "the `{label}` stat covers the days of `compare_between`, which no range replaces: leave out \
                         its `ranges`, or compare with `compare_previous`"
                    )));
                }
                (Covers::Range(range), Some(Ranges { offered, .. })) if !offered.contains(&range) => {
                    return Err(laravel::Error::msg(format!(
                        "the `{label}` stat covers {range} until the user picks a range, which isn't one of its \
                         `ranges`: add it to them"
                    )));
                }
                (Covers::Range(range), Some(Ranges { offered, picked })) => {
                    let range = picked.unwrap_or(range);
                    (Covers::Range(range), Some((range, offered)))
                }
            };
            let (value, comparison) = compared(aggregate, date, moment, covers, move |within| {
                M::aggregate(copy(&query), aggregate, Some(within))
            })
            .await?;
            let stat = stat(label, value).comparison(comparison);
            Ok(match picked {
                None => stat,
                Some((range, offered)) => stat.ranged(range, offered),
            })
        })
    }
}

// The value of `aggregate` over the rows whose `date` falls within what the stat covers, and how it compares with its
// value over the span before it, as `run` reads each.
pub(crate) async fn compared(
    aggregate: Aggregate,
    date: &'static str,
    moment: Held,
    covers: Covers,
    run: impl Fn(Within) -> BoxFuture<'static, Value>,
) -> laravel::Result<(Value, StatComparison)> {
    let now = laravel::now().with_time_zone(i18n::timezone());
    let periods = match covers {
        Covers::Range(range) => Periods::of(range, &now)?,
        Covers::Days(from, to) => Periods::between(from, to, &now)?,
    };
    let within = |(from, to): (Timestamp, Timestamp)| -> laravel::Result<Within> {
        let held = |at: Timestamp| moment(&at.to_zoned_datetime(now.time_zone().clone()));
        Ok(Within {
            date,
            from: held(from)?,
            to: held(to)?,
        })
    };
    let previous = run(within(periods.previous)?).await?;
    let value = run(within(periods.current)?).await?;
    let value = zero_for_no_sum(aggregate, value);
    let comparison = StatComparison {
        change: change(&value, &zero_for_no_sum(aggregate, previous)),
        days: periods.days,
    };
    Ok((value, comparison))
}

// What a stat's range covers up to now, and the span that it compares with: the days before its last days, or the same
// stretch of the month, the quarter or the year before, which ends on the same day of it, or on its last day when that
// is earlier, as March 31's ends on February 28. A month, a quarter and a year start at a midnight of now's zone.
struct Periods {
    current: (Timestamp, Timestamp),
    previous: (Timestamp, Timestamp),
    days: u32,
}

impl Periods {
    fn of(range: StatRange, now: &ZonedDateTime) -> laravel::Result<Self> {
        let end = now.timestamp();
        Ok(match range {
            StatRange::Days(days) => {
                let window = (i64::from(days.get()) * 24).hours();
                let start = end.checked_sub(window)?;
                Self {
                    current: (start, end),
                    previous: (start.checked_sub(window)?, start),
                    days: days.get(),
                }
            }
            StatRange::MonthToDate => Self::to_date(now, now.date().first_of_month(), 1.month())?,
            StatRange::QuarterToDate => {
                let month = now.date().first_of_month();
                let quarter = month.checked_sub(((month.month() - 1) % 3).months())?;
                Self::to_date(now, quarter, 3.months())?
            }
            StatRange::YearToDate => Self::to_date(now, now.date().first_of_year(), 1.year())?,
        })
    }

    // The days from `from` to `to`, and as many before them. Days after today are left out, and today ends now.
    fn between(from: civil::Date, to: civil::Date, now: &ZonedDateTime) -> laravel::Result<Self> {
        let today = now.date();
        let (from, to) = (from.min(to), from.max(to));
        let to = if from <= today { to.min(today) } else { to };
        let days = from.until(to)?.get_days() + 1;
        let back = i64::from(days).days();
        let midnight = |day: civil::Date| day.to_zoned_datetime(now.time_zone().clone());
        let start = midnight(from)?.timestamp();
        let (end, previous_end) = if to == today {
            (now.timestamp(), now.checked_sub(back)?.timestamp())
        } else {
            (midnight(to.tomorrow()?)?.timestamp(), start)
        };
        Ok(Self {
            current: (start, end),
            previous: (midnight(from.checked_sub(back)?)?.timestamp(), previous_end),
            days: days.unsigned_abs(),
        })
    }

    fn to_date(now: &ZonedDateTime, first: civil::Date, back: Span) -> laravel::Result<Self> {
        let midnight = |day: civil::Date| day.to_zoned_datetime(now.time_zone().clone());
        Ok(Self {
            current: (midnight(first)?.timestamp(), now.timestamp()),
            previous: (
                midnight(first.checked_sub(back)?)?.timestamp(),
                now.checked_sub(back)?.timestamp(),
            ),
            days: (first.until(now.date())?.get_days() + 1).unsigned_abs(),
        })
    }
}

fn stat(label: String, value: Value) -> Stat {
    let text = value.is_string();
    let stat = Stat::new(label, value);
    if text { stat.numeric() } else { stat }
}

pub(crate) fn zero_for_no_sum(aggregate: Aggregate, value: Value) -> Value {
    match value {
        Value::Null if aggregate.function == Function::Sum => Value::from(0),
        value => value,
    }
}

fn change(value: &Value, previous: &Value) -> Option<f64> {
    let number = |value: &Value| value.as_f64().or_else(|| value.as_str()?.parse().ok());
    let (value, previous) = (number(value)?, number(previous)?);
    (previous != 0.0).then(|| (value - previous) / previous.abs())
}

/// An aggregate of a query's rows per minute, hour, day, week, month or year of a date column, over
/// a range of them, which the aggregate as the terminal call computes:
/// `Trend::of(Post::query(), Post::created_at).per(Interval::Week).last(8).count().await?`.
///
/// Every bucket of the range has a value, `0` for one without rows, so that a chart's labels are
/// evenly spaced. A day, a week, a month and a year start at a midnight of the time zone that the page
/// shows its dates in, as the ranges of a [`Stat`] do, whatever its offset from UTC is by then. They
/// read alike on PostgreSQL, MySQL, MariaDB and SQLite.
#[must_use = "a trend runs at its terminal call: `count`, `sum`, `avg`, `min` or `max`"]
pub struct Trend<M: HasQuery> {
    query: M::Query,
    date: &'static str,
    moment: Held,
    interval: Interval,
    week_start: Weekday,
    range: Range,
    link: Option<LinkOf>,
    model: PhantomData<fn() -> M>,
}

impl<M: HasQuery> std::fmt::Debug for Trend<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Trend")
            .field("date", &self.date)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Copy)]
enum Range {
    Last(u32),
    Between(civil::Date, civil::Date),
}

/// A bucket of a [`Trend`]: when it starts, how long it spans, and the aggregate's value.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TrendValue {
    /// The bucket's first moment, in the time zone that the page shows its dates in.
    pub start: ZonedDateTime,
    /// How long the bucket spans.
    pub interval: Interval,
    /// The aggregate's value over the bucket's rows.
    pub aggregate: f64,
    /// Whether the bucket is still in progress, as today's is.
    pub partial: bool,
    pub(super) link: Option<ListLink>,
}

impl TrendValue {
    /// The bucket that starts at `start` and has ended.
    pub const fn new(start: ZonedDateTime, interval: Interval, aggregate: f64) -> Self {
        Self {
            start,
            interval,
            aggregate,
            partial: false,
            link: None,
        }
    }

    /// The bucket's label, which a chart's renderer writes in the page's locale: its first day in
    /// ISO 8601, as `2026-12-03`, or for a minute or an hour, its first moment in UTC, as
    /// `2026-12-03T10:00:00Z`.
    pub fn label(&self) -> String {
        match self.interval {
            Interval::Minute | Interval::Hour => self.start.timestamp().to_string(),
            _ => self.start.date().to_string(),
        }
    }
}

impl<M: Aggregates> Trend<M> {
    /// The trend of `query`'s rows by `date`, a date column of their model: a bucket per day of the
    /// last 30 unless [`per`](Self::per) and [`last`](Self::last) or [`between`](Self::between) set
    /// others.
    pub fn of<D>(query: M::Query, date: D) -> Self
    where
        D: ModelColumn<M>,
        D::Value: DateTime,
    {
        Self {
            query,
            date: date.name(),
            moment: Moment::of::<D::Value>,
            interval: Interval::Day,
            week_start: Weekday::Monday,
            range: Range::Last(30),
            link: None,
            model: PhantomData,
        }
    }

    /// Buckets the rows per `interval`, a day unless set.
    pub fn per(mut self, interval: Interval) -> Self {
        self.interval = interval;
        self
    }

    /// Starts each week on `day`, Monday unless set, as ISO 8601 weeks do.
    pub fn first_day_of_week(mut self, day: Weekday) -> Self {
        self.week_start = day;
        self
    }

    /// The last `count` buckets, the current one included: the last 30 unless set.
    pub fn last(mut self, count: u32) -> Self {
        self.range = Range::Last(count.max(1));
        self
    }

    /// The buckets from the one of `from` to the one of `to`, both included, of the rows dated on
    /// those days.
    pub fn between(mut self, from: civil::Date, to: civil::Date) -> Self {
        self.range = Range::Between(from.min(to), from.max(to));
        self
    }

    /// Links each value to the list that `url` returns for its bucket, which a chart opens for a user
    /// who may see that list. `url` takes the bucket's days as a [`DateFilter`](crate::table::DateFilter)
    /// does, as `2026-12-01..2026-12-07`, or for a minute or an hour, its times, as
    /// `2026-12-01T09:00..2026-12-01T09:59`, which a filter with a time takes:
    /// `.url_with(|days| ListUrl::<PostResource>::new().filter(Post::created_at, days))`.
    pub fn url_with<R: ModelResource>(mut self, url: impl Fn(&str) -> ListUrl<R> + Send + Sync + 'static) -> Self {
        self.link = Some(link_of(url));
        self
    }

    /// The number of the query's rows per bucket.
    pub fn count(self) -> BoxFuture<'static, Vec<TrendValue>> {
        self.run(Aggregate::count())
    }

    /// The sum of `column` over the query's rows per bucket.
    pub fn sum<C>(self, column: C) -> BoxFuture<'static, Vec<TrendValue>>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        self.run(Aggregate::of(Function::Sum, column))
    }

    /// The average of `column` over the query's rows per bucket.
    pub fn avg<C>(self, column: C) -> BoxFuture<'static, Vec<TrendValue>>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        self.run(Aggregate::of(Function::Avg, column))
    }

    /// The smallest value of `column` among the query's rows per bucket.
    pub fn min<C>(self, column: C) -> BoxFuture<'static, Vec<TrendValue>>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        self.run(Aggregate::of(Function::Min, column))
    }

    /// The largest value of `column` among the query's rows per bucket.
    pub fn max<C>(self, column: C) -> BoxFuture<'static, Vec<TrendValue>>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        self.run(Aggregate::of(Function::Max, column))
    }

    fn run(self, aggregate: Aggregate) -> BoxFuture<'static, Vec<TrendValue>> {
        let Self {
            query,
            date,
            moment,
            interval,
            week_start,
            range,
            link,
            ..
        } = self;
        let calendar = Calendar { interval, week_start };
        Box::pin(async move {
            let span = calendar.span(range, date, moment)?;
            let rows = M::trend(query, aggregate, span.buckets()).await?;
            let mut values = span.fill(aggregate.function, &rows)?;
            if let Some(link) = link {
                for (value, days) in values.iter_mut().zip(span.filters()?) {
                    value.link = Some(link(&days));
                }
            }
            Ok(values)
        })
    }
}

// The last `last` buckets of `interval` by `date`, weeks from Monday, as a `Trend` reads them, from the rows that `rows`
// reads.
pub(crate) async fn last_buckets(
    interval: Interval,
    last: u32,
    date: (&'static str, Held),
    function: Function,
    rows: impl FnOnce(Buckets) -> BoxFuture<'static, Vec<TrendRow>>,
) -> laravel::Result<Vec<TrendValue>> {
    let calendar = Calendar {
        interval,
        week_start: Weekday::Monday,
    };
    let span = calendar.span(Range::Last(last.max(1)), date.0, date.1)?;
    let rows = rows(span.buckets()).await?;
    span.fill(function, &rows)
}

#[derive(Debug, Clone, Copy)]
struct Calendar {
    interval: Interval,
    week_start: Weekday,
}

// The buckets of a trend's range, whose starts are times on `clock`.
struct CalendarSpan {
    calendar: Calendar,
    within: Within,
    from: civil::DateTime,
    to: civil::DateTime,
    now: civil::DateTime,
    zone: TimeZone,
    clock: TimeZone,
}

impl Calendar {
    fn span(self, range: Range, date: &'static str, moment: Held) -> laravel::Result<CalendarSpan> {
        self.span_at(range, date, moment, laravel::now().timestamp(), i18n::timezone())
    }

    fn span_at(
        self,
        range: Range,
        date: &'static str,
        moment: Held,
        now: Timestamp,
        zone: TimeZone,
    ) -> laravel::Result<CalendarSpan> {
        let first = |day: civil::Date| zone.to_timestamp(day.at(0, 0, 0, 0));
        let anchor = match range {
            Range::Last(_) => now,
            Range::Between(from, _) => first(from)?,
        };
        let clock = self.clock(&zone, anchor)?;
        let now = clock.to_datetime(now);
        let (from, to) = match range {
            Range::Last(count) => {
                let current = self.start(now);
                let mut from = current;
                for _ in 1..count {
                    from = self.start(from.checked_sub(1.nanosecond())?);
                }
                (from, self.next(current)?)
            }
            Range::Between(from, to) if self.is_exact() => (
                clock.to_datetime(first(from)?),
                clock.to_datetime(first(to.tomorrow()?)?),
            ),
            Range::Between(from, to) => (self.start(from.at(0, 0, 0, 0)), to.tomorrow()?.at(0, 0, 0, 0)),
        };
        let held = |at: civil::DateTime| moment(&clock.to_timestamp(at)?.to_zoned_datetime(zone.clone()));
        let within = Within {
            date,
            from: held(from)?,
            to: held(to)?,
        };
        Ok(CalendarSpan {
            calendar: self,
            within,
            from,
            to,
            now,
            zone,
            clock,
        })
    }

    // Whether each bucket lasts as long as any other, where a change of the clocks makes a day longer or shorter.
    fn is_exact(self) -> bool {
        matches!(self.interval, Interval::Minute | Interval::Hour)
    }

    // The clock that shows midnight where a day starts. An hour starts where `zone` shows a whole one by its offset at
    // `at`, so the hour that a change of the clocks repeats is two.
    fn clock(self, zone: &TimeZone, at: Timestamp) -> laravel::Result<TimeZone> {
        let length = match self.interval {
            Interval::Minute => 60,
            Interval::Hour => 3600,
            _ => return Ok(zone.clone()),
        };
        let offset = zone.to_offset(at).seconds().rem_euclid(length);
        Ok(TimeZone::fixed(Offset::from_seconds(offset)?))
    }

    fn start(self, at: civil::DateTime) -> civil::DateTime {
        let date = at.date();
        match self.interval {
            Interval::Minute => date.at(at.hour(), at.minute(), 0, 0),
            Interval::Hour => date.at(at.hour(), 0, 0, 0),
            Interval::Day => date.at(0, 0, 0, 0),
            Interval::Week => {
                let offset = date.weekday().since(self.week_start);
                date.checked_sub(i64::from(offset).days())
                    .unwrap_or(date)
                    .at(0, 0, 0, 0)
            }
            Interval::Month => date.first_of_month().at(0, 0, 0, 0),
            Interval::Year => date.first_of_year().at(0, 0, 0, 0),
        }
    }

    fn next(self, start: civil::DateTime) -> laravel::Result<civil::DateTime> {
        let step = match self.interval {
            Interval::Minute => 1.minute(),
            Interval::Hour => 1.hour(),
            Interval::Day => 1.day(),
            Interval::Week => 1.week(),
            Interval::Month => 1.month(),
            Interval::Year => 1.year(),
        };
        Ok(start.checked_add(step)?)
    }
}

impl CalendarSpan {
    fn buckets(&self) -> Buckets {
        Buckets {
            within: self.within,
            interval: match self.calendar.interval {
                Interval::Week => Interval::Day,
                interval => interval,
            },
            stretches: match (self.within.from, self.within.to) {
                (Moment::Timestamp(from), Moment::Timestamp(to)) => stretches(&self.clock, from, to),
                _ => Vec::new(),
            },
        }
    }

    // The start of the bucket that holds `row`. A column without a time zone gives a time of `zone`.
    fn start(&self, row: &TrendRow) -> laravel::Result<civil::DateTime> {
        let at = match self.within.from {
            Moment::Timestamp(_) => row.start,
            Moment::DateTime(_) | Moment::Date(_) => self.clock.to_datetime(self.zone.to_timestamp(row.start)?),
        };
        Ok(self.calendar.start(at))
    }

    // What a date filter takes to keep the rows of each bucket.
    fn filters(&self) -> laravel::Result<Vec<String>> {
        let mut filters = Vec::new();
        let mut start = self.from;
        while start < self.to {
            let next = self.calendar.next(start)?;
            filters.push(self.filter(start, next)?);
            start = next;
        }
        Ok(filters)
    }

    // The first and the last day from `start` to `next`, or the first and the last minute.
    fn filter(&self, start: civil::DateTime, next: civil::DateTime) -> laravel::Result<String> {
        let until = next.min(self.to);
        if !self.calendar.is_exact() {
            return Ok(format!("{}..{}", start.date(), until.date().yesterday()?));
        }
        let shown = |at: civil::DateTime| -> laravel::Result<_> {
            let at = self.zone.to_datetime(self.clock.to_timestamp(at)?);
            Ok(at.strftime("%Y-%m-%dT%H:%M"))
        };
        Ok(format!("{}..{}", shown(start)?, shown(until.checked_sub(1.minute())?)?))
    }

    // Every bucket, with the value of its `rows`.
    fn fill(&self, function: Function, rows: &[TrendRow]) -> laravel::Result<Vec<TrendValue>> {
        let starts = rows
            .iter()
            .map(|row| self.start(row))
            .collect::<laravel::Result<Vec<_>>>()?;
        let mut values = Vec::new();
        let mut start = self.from;
        while start < self.to {
            let next = self.calendar.next(start)?;
            let bucket = rows
                .iter()
                .zip(&starts)
                .filter_map(|(row, of)| (*of == start).then_some(row));
            values.push(TrendValue {
                start: self.clock.to_timestamp(start)?.to_zoned_datetime(self.zone.clone()),
                interval: self.calendar.interval,
                aggregate: combine(function, bucket),
                partial: start <= self.now && self.now < next,
                link: None,
            });
            start = next;
        }
        Ok(values)
    }
}

// The stretches from `from` to `to` over each of which `clock` keeps its offset, none for a clock that keeps to UTC.
fn stretches(clock: &TimeZone, from: Timestamp, to: Timestamp) -> Vec<Stretch> {
    let changes = clock.following(from).map(|change| change.timestamp());
    let mut start = from;
    let mut stretches: Vec<Stretch> = Vec::new();
    for until in changes.take_while(|change| *change < to).chain([to]) {
        let offset = clock.to_offset(start).seconds();
        match stretches.last_mut() {
            Some(last) if last.offset == offset => last.until = until,
            _ => stretches.push(Stretch { until, offset }),
        }
        start = until;
    }
    if stretches.iter().all(|stretch| stretch.offset == 0) {
        stretches.clear();
    }
    stretches
}

fn combine<'a>(function: Function, rows: impl Iterator<Item = &'a TrendRow>) -> f64 {
    let rows: Vec<Bucket<'_>> = rows
        .map(|row| Bucket {
            value: row.value,
            count: row.count,
            sum: row.sum.as_ref(),
        })
        .collect();
    combined(function, &rows)
}

// What one bucket or group of a query's rows adds to those that join it.
struct Bucket<'a> {
    value: f64,
    count: f64,
    sum: Option<&'a Decimal>,
}

fn combined(function: Function, rows: &[Bucket<'_>]) -> f64 {
    // One whose rows hold no value reads as 0, which would pass for the least or the greatest.
    let rows: Vec<&Bucket<'_>> = rows.iter().filter(|row| row.count > 0.0).collect();
    if rows.is_empty() {
        return 0.0;
    }
    match function {
        Function::Count | Function::Sum => rows.iter().map(|row| row.value).sum(),
        Function::Min => rows.iter().map(|row| row.value).fold(f64::INFINITY, f64::min),
        Function::Max => rows.iter().map(|row| row.value).fold(f64::NEG_INFINITY, f64::max),
        // A `Decimal` column's days add up their exact sums, which divide once.
        Function::Avg if rows.iter().all(|row| row.sum.is_some()) => {
            let sum: Decimal = rows.iter().filter_map(|row| row.sum).sum();
            let count = rows.iter().map(|row| row.count as i64).sum();
            to_f64(decimal_average(Some(sum), count))
        }
        Function::Avg => {
            let count: f64 = rows.iter().map(|row| row.count).sum();
            match count {
                0.0 => 0.0,
                count => rows.iter().map(|row| row.value * row.count).sum::<f64>() / count,
            }
        }
    }
}

/// An aggregate of a query's rows per value of a column, as one `GROUP BY`, which the aggregate as the
/// terminal call computes.
///
/// A column whose type has options, or a `bool`, names its groups by its values:
/// `Partition::of(subscribers, Subscriber::status).count().await?` has a group per option, in their
/// order, `0` for one that no row holds, and `true` and `false` read as the panel's messages
/// `values.true` and `values.false`. The rows without a value count under "Other", the panel's
/// `widgets.chart.other`, which shows when it isn't `0`.
///
/// A foreign key, as a relationship select writes one, is named by the related records once
/// [`labels`](Self::labels) names their column, which joins the related model:
/// `Partition::of(posts, Post::category_id).labels(Category::name).count().await?`. A label of a model
/// whose key the column can't hold fails to compile, and a record without a related one is left out.
#[must_use = "a partition runs at its terminal call"]
pub struct Partition<M: HasQuery, K, L = ()> {
    query: M::Query,
    column: &'static str,
    key: PhantomData<fn() -> K>,
    labels: L,
    link: Option<LinkOf>,
}

impl<M: HasQuery, K, L> std::fmt::Debug for Partition<M, K, L> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Partition")
            .field("column", &self.column)
            .finish_non_exhaustive()
    }
}

/// A group of a [`Partition`]: its label, and the aggregate's value over its rows.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PartitionValue {
    /// The option's or the related record's label.
    pub label: String,
    /// The aggregate's value over the group's rows.
    pub aggregate: f64,
    pub(super) link: Option<ListLink>,
}

impl PartitionValue {
    /// The group labelled `label`.
    pub fn new(label: impl Into<String>, aggregate: f64) -> Self {
        Self {
            label: label.into(),
            aggregate,
            link: None,
        }
    }
}

impl<M: Aggregates, K> Partition<M, K> {
    /// The partition of `query`'s rows by `column`, a column of their model whose type has options or
    /// is a `bool`, or a foreign key, which [`labels`](Self::labels) labels by the related records.
    pub fn of<C: ModelColumn<M, Value = K>>(query: M::Query, column: C) -> Self {
        Self {
            query,
            column: column.name(),
            key: PhantomData,
            labels: (),
            link: None,
        }
    }

    /// Labels each group with `label`, a text column of the related model whose key the partition's
    /// column holds, as `Category::name` for `Post::category_id`.
    pub fn labels<R, L>(self, label: L) -> Partition<M, K, PartitionLabels>
    where
        R: Aggregates + HasKey,
        L: ModelColumn<R>,
        L::Value: Text,
        K: KeyOf<R::Key>,
    {
        Partition {
            query: self.query,
            column: self.column,
            key: PhantomData,
            labels: PartitionLabels {
                table: R::table(),
                key: R::key(),
                column: label.name(),
            },
            link: self.link,
        }
    }
}

impl<M: Aggregates, K, L> Partition<M, K, L> {
    /// Links each value to the list that `url` returns for its group, which a chart opens for a user
    /// who may see that list. `url` takes the group's value as a filter does, an option's or a related
    /// record's key: `.url_with(|status| ListUrl::<PostResource>::new().filter(Post::status, status))`.
    /// "Other" leads nowhere.
    pub fn url_with<R: ModelResource>(mut self, url: impl Fn(&str) -> ListUrl<R> + Send + Sync + 'static) -> Self {
        self.link = Some(link_of(url));
        self
    }
}

impl<M: Aggregates, K: Decode + Serialize + Send + 'static> Partition<M, K, PartitionLabels> {
    /// The number of the query's rows per group.
    pub fn count(self) -> BoxFuture<'static, Vec<PartitionValue>> {
        self.run(Aggregate::count())
    }

    /// The sum of `value` over the query's rows per group.
    pub fn sum<V>(self, value: V) -> BoxFuture<'static, Vec<PartitionValue>>
    where
        V: ModelColumn<M>,
        V::Value: Summable,
    {
        self.run(Aggregate::of(Function::Sum, value))
    }

    /// The average of `value` over the query's rows per group.
    pub fn avg<V>(self, value: V) -> BoxFuture<'static, Vec<PartitionValue>>
    where
        V: ModelColumn<M>,
        V::Value: Summable,
    {
        self.run(Aggregate::of(Function::Avg, value))
    }

    /// The smallest value of `value` among the query's rows per group.
    pub fn min<V>(self, value: V) -> BoxFuture<'static, Vec<PartitionValue>>
    where
        V: ModelColumn<M>,
        V::Value: Summable,
    {
        self.run(Aggregate::of(Function::Min, value))
    }

    /// The largest value of `value` among the query's rows per group.
    pub fn max<V>(self, value: V) -> BoxFuture<'static, Vec<PartitionValue>>
    where
        V: ModelColumn<M>,
        V::Value: Summable,
    {
        self.run(Aggregate::of(Function::Max, value))
    }

    fn run(self, aggregate: Aggregate) -> BoxFuture<'static, Vec<PartitionValue>> {
        let groups = M::partition(self.query, aggregate, self.column, decoded::<K>, self.labels);
        let link = self.link;
        Box::pin(async move {
            Ok(groups
                .await?
                .into_iter()
                .map(|(key, label, aggregate)| PartitionValue {
                    label,
                    aggregate,
                    link: link.as_ref().map(|link| link(&filter_text(&key))),
                })
                .collect())
        })
    }
}

impl<M: Aggregates, K: Grouped> Partition<M, K> {
    /// The number of the query's rows per value.
    pub fn count(self) -> BoxFuture<'static, Vec<PartitionValue>> {
        self.run(Aggregate::count())
    }

    /// The sum of `value` over the query's rows per value.
    pub fn sum<V>(self, value: V) -> BoxFuture<'static, Vec<PartitionValue>>
    where
        V: ModelColumn<M>,
        V::Value: Summable,
    {
        self.run(Aggregate::of(Function::Sum, value))
    }

    /// The average of `value` over the query's rows per value.
    pub fn avg<V>(self, value: V) -> BoxFuture<'static, Vec<PartitionValue>>
    where
        V: ModelColumn<M>,
        V::Value: Summable,
    {
        self.run(Aggregate::of(Function::Avg, value))
    }

    /// The smallest value of `value` among the query's rows per value.
    pub fn min<V>(self, value: V) -> BoxFuture<'static, Vec<PartitionValue>>
    where
        V: ModelColumn<M>,
        V::Value: Summable,
    {
        self.run(Aggregate::of(Function::Min, value))
    }

    /// The largest value of `value` among the query's rows per value.
    pub fn max<V>(self, value: V) -> BoxFuture<'static, Vec<PartitionValue>>
    where
        V: ModelColumn<M>,
        V::Value: Summable,
    {
        self.run(Aggregate::of(Function::Max, value))
    }

    fn run(self, aggregate: Aggregate) -> BoxFuture<'static, Vec<PartitionValue>> {
        let rows = M::group::<Option<K>>(self.query, aggregate, self.column);
        let link = self.link;
        Box::pin(async move {
            let rows = rows
                .await?
                .into_iter()
                .map(|row| {
                    Ok(GroupRow {
                        key: serde_json::to_value(row.key)?,
                        value: row.value,
                        count: row.count,
                        sum: row.sum,
                    })
                })
                .collect::<laravel::Result<Vec<_>>>()?;
            let named = K::GROUPS.named(|key| Box::pin(crate::panel::message(key))).await?;
            let (mut groups, other) = arranged(aggregate.function, rows, &named);
            if let Some(link) = link {
                for (group, (value, _)) in groups.iter_mut().zip(&named) {
                    group.link = Some(link(&filter_text(value)));
                }
            }
            if let Some(aggregate) = other {
                groups.push(PartitionValue::new(crate::panel::message(OTHER).await?, aggregate));
            }
            Ok(groups)
        })
    }
}

type LinkOf = Box<dyn Fn(&str) -> ListLink + Send + Sync>;

fn link_of<R: ModelResource>(url: impl Fn(&str) -> ListUrl<R> + Send + Sync + 'static) -> LinkOf {
    Box::new(move |value| url(value).into_link())
}

fn decoded<K: Decode + Serialize>(row: &Row, index: usize) -> laravel::Result<Value> {
    Ok(serde_json::to_value(K::decode(row, index)?)?)
}

// `value` as the query string carries it in a filter.
fn filter_text(value: &Value) -> Cow<'_, str> {
    match value {
        Value::String(text) => Cow::Borrowed(text),
        value => Cow::Owned(value.to_string()),
    }
}

/// A column type whose own values name the groups of a [`Partition`]: a type with options, such as
/// an enum that derives [`HasOptions`], a `bool`, or an `Option` of one.
#[diagnostic::on_unimplemented(
    message = "a partition can't name its groups by the values of a column of type `{Self}`",
    label = "this column has neither options nor `true` and `false`",
    note = "`Partition::of` takes a column whose type has options, a `bool`, or an `Option` of one; a foreign key takes `labels` with the related model's column that labels each group"
)]
pub trait Grouped: Decode + Serialize + Send + 'static {
    /// The values that name the groups.
    const GROUPS: Groups;
}

/// The values of a [`Grouped`] column that name its groups, in their order.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Groups {
    /// The type's options as JSON, each with its label.
    Options(fn() -> Vec<(Value, String)>),
    /// `true` and `false`, labelled with the panel's messages `values.true` and `values.false`.
    Boolean,
}

impl Groups {
    // Each value as JSON with its label, the messages of a boolean's in `message`'s catalogs.
    pub(crate) async fn named<'a>(
        self,
        message: impl Fn(&'static str) -> BoxFuture<'a, String>,
    ) -> laravel::Result<Vec<(Value, String)>> {
        Ok(match self {
            Self::Options(options) => options(),
            Self::Boolean => vec![
                (Value::Bool(true), message("values.true").await?),
                (Value::Bool(false), message("values.false").await?),
            ],
        })
    }
}

impl<T: HasOptions + Decode + Serialize + Send> Grouped for T {
    const GROUPS: Groups = Groups::Options(options_as_json::<T>);
}

impl<T: HasOptions + Decode + Serialize + Send> Grouped for Option<T> {
    const GROUPS: Groups = Groups::Options(options_as_json::<T>);
}

impl Grouped for bool {
    const GROUPS: Groups = Groups::Boolean;
}

impl Grouped for Option<bool> {
    const GROUPS: Groups = Groups::Boolean;
}

fn options_as_json<T: HasOptions + Serialize>() -> Vec<(Value, String)> {
    T::options()
        .into_iter()
        .map(|(value, label)| (serde_json::to_value(value).unwrap_or(Value::Null), label.text()))
        .collect()
}

/// The most groups that a partition by a column's values shows, the last of them "Other" when the
/// rows hold more values.
pub(crate) const MAX_GROUPS: usize = 50;

/// The key of the label of the group of the rows that no other group of a partition holds.
pub(crate) const OTHER: &str = "widgets.chart.other";

// A group for each of `named`, in its order, with `0` for a value that no row holds, and the value of "Other": the rows
// without a value or of a value that `named` doesn't hold, and those of the values past `MAX_GROUPS`, unless it is `0`.
pub(crate) fn arranged(
    function: Function,
    rows: Vec<GroupRow<Value>>,
    named: &[(Value, String)],
) -> (Vec<PartitionValue>, Option<f64>) {
    let shown = named.len().min(MAX_GROUPS - 1);
    let mut groups: Vec<PartitionValue> = named[..shown]
        .iter()
        .map(|(_, label)| PartitionValue::new(label.clone(), 0.0))
        .collect();
    let mut rest = Vec::new();
    for row in rows {
        match named[..shown].iter().position(|(value, _)| *value == row.key) {
            Some(index) => groups[index].aggregate = row.value,
            None => rest.push(row),
        }
    }
    (groups, other(function, &rest))
}

// The rows of each related record's key, the most value first and then the least key, up to `MAX_GROUPS - 1` of them,
// and the rest: the rows past them and those that relate no record.
pub(crate) fn ranked(rows: Vec<GroupRow<Value>>) -> (Vec<GroupRow<Value>>, Vec<GroupRow<Value>>) {
    let (mut keyed, mut rest): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| !row.key.is_null());
    keyed.sort_by(|a, b| b.value.total_cmp(&a.value).then_with(|| key_order(&a.key, &b.key)));
    rest.extend(keyed.split_off(keyed.len().min(MAX_GROUPS - 1)));
    (keyed, rest)
}

fn key_order(a: &Value, b: &Value) -> std::cmp::Ordering {
    match (a.as_i64(), b.as_i64()) {
        (Some(a), Some(b)) => a.cmp(&b),
        _ => match (a.as_str(), b.as_str()) {
            (Some(a), Some(b)) => a.cmp(b),
            _ => a.to_string().cmp(&b.to_string()),
        },
    }
}

// The value of `rows` together, as "Other" shows it, unless it is `0`.
pub(crate) fn other(function: Function, rows: &[GroupRow<Value>]) -> Option<f64> {
    let buckets: Vec<Bucket<'_>> = rows
        .iter()
        .map(|row| Bucket {
            value: row.value,
            count: row.count,
            sum: row.sum.as_ref(),
        })
        .collect();
    let value = combined(function, &buckets);
    (value != 0.0).then_some(value)
}

#[cfg(test)]
mod tests {
    use laravel::time::civil::{date, datetime};
    use serde_json::json;

    use super::*;

    use crate::ready::ready;

    struct GiftCard;

    #[derive(Clone)]
    struct GiftCards(Value);

    impl HasQuery for GiftCard {
        type Query = GiftCards;
    }

    impl AggregateQuery for GiftCards {
        type Model = GiftCard;
    }

    struct Field<T>(&'static str, PhantomData<fn() -> T>);

    impl<T> ModelColumn<GiftCard> for Field<T> {
        type Value = T;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    const AMOUNT: Field<Decimal> = Field("amount", PhantomData);
    const SOLD_AT: Field<Timestamp> = Field("sold_at", PhantomData);
    const CATEGORY_ID: Field<i64> = Field("category_id", PhantomData);

    impl Aggregates for GiftCard {
        fn model_name() -> &'static str {
            "GiftCard"
        }

        fn table() -> &'static str {
            "gift_cards"
        }

        fn key() -> &'static str {
            "id"
        }

        fn aggregate(query: GiftCards, _: Aggregate, _: Option<Within>) -> BoxFuture<'static, Value> {
            Box::pin(async move { Ok(query.0) })
        }

        fn trend(_: GiftCards, _: Aggregate, _: Buckets) -> BoxFuture<'static, Vec<TrendRow>> {
            Box::pin(async { Ok(Vec::new()) })
        }

        fn partition(
            query: GiftCards,
            aggregate: Aggregate,
            column: &'static str,
            _: fn(&Row, usize) -> laravel::Result<Value>,
            labels: PartitionLabels,
        ) -> BoxFuture<'static, Vec<(Value, String, f64)>> {
            let label = format!(
                "{:?} of {column} by {}.{}",
                aggregate.function, labels.table, labels.column
            );
            Box::pin(async move { Ok(vec![(json!(1), label, query.0.as_f64().unwrap_or_default())]) })
        }

        fn group<K: Decode + Send + 'static>(
            _: GiftCards,
            _: Aggregate,
            _: &'static str,
        ) -> BoxFuture<'static, Vec<GroupRow<K>>> {
            Box::pin(async { Ok(Vec::new()) })
        }
    }

    #[derive(Clone, Copy, Serialize)]
    #[serde(rename_all = "snake_case")]
    enum Design {
        Classic,
        Birthday,
    }

    impl crate::HasLabel for Design {
        fn label(&self) -> Label {
            match self {
                Self::Classic => "Classic",
                Self::Birthday => "Birthday",
            }
            .into()
        }
    }

    impl HasOptions for Design {
        const VALUES: &'static [Self] = &[Self::Classic, Self::Birthday];
    }

    impl Decode for Design {
        fn decode(_: &Row, _: usize) -> laravel::Result<Self> {
            Err(laravel::Error::msg("the stand-in reads no rows"))
        }
    }

    const DESIGN: Field<Design> = Field("design", PhantomData);

    impl HasKey for GiftCard {
        type Key = i64;

        const KEY_COLUMN: &'static str = "id";
    }

    #[test]
    fn a_stat_takes_its_query_first_and_its_aggregate_last() {
        let count = ready(Stat::of(GiftCards(json!(42))).count()).unwrap();
        assert_eq!(
            serde_json::to_value(count).unwrap(),
            json!({ "label": "Gift Cards", "value": 42 })
        );
        let sum = ready(Stat::of(GiftCards(Value::Null)).sum(AMOUNT)).unwrap();
        assert_eq!(
            serde_json::to_value(sum).unwrap(),
            json!({ "label": "Amount", "value": 0 })
        );
        let labelled = ready(Stat::of(GiftCards(json!("12.50"))).label("Average card").avg(AMOUNT)).unwrap();
        assert_eq!(
            serde_json::to_value(labelled).unwrap(),
            json!({ "label": "Average card", "value": "12.50", "numeric": {} })
        );
    }

    #[test]
    fn a_comparison_spans_at_least_a_day() {
        let stat = Stat::of(GiftCards(json!(1))).compare_previous(SOLD_AT, 0);
        assert_eq!(
            stat.comparison.map(|comparison| comparison.covers),
            Some(Covers::Range(StatRange::days(1)))
        );
    }

    #[test]
    fn a_date_column_starts_a_range_on_the_first_day_that_starts_within_it() {
        let at = |text: &str| text.parse::<ZonedDateTime>().unwrap();
        let day = |text: &str| Moment::of::<civil::Date>(&at(text)).unwrap();
        assert_eq!(
            day("2026-12-01T00:00:00-05:00[America/New_York]"),
            Moment::Date(civil::date(2026, 12, 1))
        );
        assert_eq!(
            day("2026-12-09T15:30:00-05:00[America/New_York]"),
            Moment::Date(civil::date(2026, 12, 10))
        );
        assert_eq!(
            Moment::of::<civil::DateTime>(&at("2026-12-01T00:00:00+07:00[Asia/Ho_Chi_Minh]")).unwrap(),
            Moment::DateTime(civil::date(2026, 12, 1).at(0, 0, 0, 0))
        );
    }

    // `conformance/vectors/stat-ranges.json` holds the spans that every language's stats compare alike.
    #[test]
    fn a_range_compares_with_the_span_before_it() {
        let vectors: serde_json::Value =
            serde_json::from_str(include_str!("../../../../conformance/vectors/stat-ranges.json"))
                .expect("the range vectors are JSON");
        let cases = vectors["cases"].as_array().expect("the range cases");
        assert!(!cases.is_empty());
        for case in cases {
            let text = |key: &str| case[key].as_str().expect("the moment and the range are text");
            let now = text("now")
                .parse::<Timestamp>()
                .unwrap()
                .to_zoned_datetime(TimeZone::get(text("timezone")).unwrap());
            let periods = Periods::of(text("range").parse().unwrap(), &now).unwrap();
            let span = |(from, to): (Timestamp, Timestamp)| json!([from.to_string(), to.to_string()]);
            assert_eq!(span(periods.previous), case["previous"], "{case}");
            assert_eq!(span(periods.current), case["current"], "{case}");
            assert_eq!(json!(periods.days), case["days"], "{case}");
        }
        let cases = vectors["between"].as_array().expect("the cases of given days");
        assert!(!cases.is_empty());
        for case in cases {
            let text = |key: &str| case[key].as_str().expect("the moment and the days are text");
            let now = text("now")
                .parse::<Timestamp>()
                .unwrap()
                .to_zoned_datetime(TimeZone::get(text("timezone")).unwrap());
            let periods = Periods::between(text("from").parse().unwrap(), text("to").parse().unwrap(), &now).unwrap();
            let span = |(from, to): (Timestamp, Timestamp)| json!([from.to_string(), to.to_string()]);
            assert_eq!(span(periods.previous), case["previous"], "{case}");
            assert_eq!(span(periods.current), case["current"], "{case}");
            assert_eq!(json!(periods.days), case["days"], "{case}");
        }
    }

    #[test]
    fn a_stat_over_given_days_offers_no_ranges() {
        let mut stat =
            Stat::of(GiftCards(json!(1))).compare_between(SOLD_AT, civil::date(2026, 12, 1), civil::date(2026, 12, 7));
        stat.ranges = Some(Ranges {
            offered: vec![StatRange::days(7)],
            picked: None,
        });
        let error = ready(stat.count()).unwrap_err().to_string();
        assert!(error.contains("`compare_between`"), "{error}");
    }

    #[test]
    fn a_partition_aggregates_once_it_has_its_labels() {
        let groups = ready(
            Partition::of(GiftCards(json!(3)), CATEGORY_ID)
                .labels::<GiftCard, _>(Field::<String>("name", PhantomData))
                .sum(AMOUNT),
        )
        .unwrap();
        assert_eq!(
            groups,
            [PartitionValue::new("Sum of category_id by gift_cards.name", 3.0)]
        );
    }

    #[test]
    fn a_partition_by_a_column_with_options_has_a_group_for_each_in_their_order() {
        let groups = ready(Partition::of(GiftCards(Value::Null), DESIGN).count()).unwrap();
        assert_eq!(
            groups,
            [
                PartitionValue::new("Classic", 0.0),
                PartitionValue::new("Birthday", 0.0)
            ]
        );
    }

    fn group(key: Value, value: f64, count: f64) -> GroupRow<Value> {
        GroupRow {
            key,
            value,
            count,
            sum: None,
        }
    }

    fn named_values(groups: &[PartitionValue]) -> Vec<(&str, f64)> {
        groups
            .iter()
            .map(|group| (group.label.as_str(), group.aggregate))
            .collect()
    }

    #[test]
    fn values_without_a_group_count_under_other_which_shows_when_it_isnt_zero() {
        let named = [
            (json!("draft"), "Draft".to_owned()),
            (json!("sent"), "Sent".to_owned()),
            (json!("bounced"), "Bounced".to_owned()),
        ];
        let rows = vec![
            group(json!("sent"), 4.0, 4.0),
            group(Value::Null, 2.0, 2.0),
            group(json!("archived"), 1.0, 1.0),
            group(json!("draft"), 3.0, 3.0),
        ];
        let (groups, other) = arranged(Function::Count, rows, &named);
        assert_eq!(named_values(&groups), [("Draft", 3.0), ("Sent", 4.0), ("Bounced", 0.0)]);
        assert_eq!(other, Some(3.0));
        let (_, other) = arranged(Function::Count, vec![group(json!("sent"), 4.0, 4.0)], &named);
        assert_eq!(other, None);
    }

    #[test]
    fn other_averages_its_rows_by_how_many_have_a_value() {
        let named = [(json!(true), "Yes".to_owned())];
        let rows = vec![
            group(json!(false), 10.0, 1.0),
            group(Value::Null, 4.0, 3.0),
            group(json!(true), 2.0, 5.0),
        ];
        let (groups, other) = arranged(Function::Avg, rows, &named);
        assert_eq!(named_values(&groups), [("Yes", 2.0)]);
        assert_eq!(other, Some(5.5));
    }

    #[test]
    fn a_part_without_a_value_is_neither_the_least_nor_the_greatest() {
        let start = datetime(2026, 12, 1, 0, 0, 0, 0);
        let empty = || group(Value::Null, 0.0, 0.0);
        for (function, value) in [(Function::Min, 5.0), (Function::Max, -5.0)] {
            assert_eq!(
                combine(function, [row(start, 0.0, 0.0), row(start, value, 1.0)].iter()),
                value
            );
            assert_eq!(combine(function, [row(start, 0.0, 0.0)].iter()), 0.0);
            assert_eq!(
                other(function, &[empty(), group(json!("sent"), value, 1.0)]),
                Some(value)
            );
            assert_eq!(other(function, &[empty()]), None);
        }
    }

    #[test]
    fn related_records_rank_by_value_then_key_and_the_rest_counts_under_other() {
        let mut rows: Vec<GroupRow<Value>> = (1..=60).map(|key| group(json!(key), 1.0, 1.0)).collect();
        rows.push(group(json!(70), 5.0, 5.0));
        rows.push(group(Value::Null, 3.0, 3.0));
        let (shown, rest) = ranked(rows);
        assert_eq!(shown.len(), MAX_GROUPS - 1);
        assert_eq!(shown[0].key, json!(70));
        // Among equal values, the least key first.
        assert_eq!(shown[1].key, json!(1));
        assert_eq!(shown[48].key, json!(48));
        assert_eq!(rest.len(), 13);
        assert_eq!(other(Function::Count, &rest), Some(15.0));
        assert_eq!(other(Function::Count, &[]), None);
    }

    #[test]
    fn options_past_the_most_groups_count_under_other() {
        let named: Vec<(Value, String)> = (0..60).map(|value| (json!(value), value.to_string())).collect();
        let rows = (0..60).map(|value| group(json!(value), 1.0, 1.0)).collect();
        let (groups, other) = arranged(Function::Sum, rows, &named);
        assert_eq!(groups.len(), MAX_GROUPS - 1);
        assert_eq!(groups.last().map(|group| group.label.as_str()), Some("48"));
        assert_eq!(other, Some(11.0));
    }

    #[test]
    fn a_trend_starts_from_its_query_and_date_with_the_last_30_days() {
        let trend = Trend::of(GiftCards(Value::Null), SOLD_AT).per(Interval::Week).last(0);
        assert_eq!((trend.date, trend.interval), ("sold_at", Interval::Week));
        assert!(matches!(trend.range, Range::Last(1)));
        assert!(matches!(
            Trend::of(GiftCards(Value::Null), SOLD_AT).range,
            Range::Last(30)
        ));
    }

    fn week(week_start: Weekday) -> Calendar {
        Calendar {
            interval: Interval::Week,
            week_start,
        }
    }

    fn calendar(interval: Interval) -> Calendar {
        Calendar {
            interval,
            week_start: Weekday::Monday,
        }
    }

    fn row(start: civil::DateTime, value: f64, count: f64) -> TrendRow {
        TrendRow {
            start,
            value,
            count,
            sum: None,
        }
    }

    fn decimal(text: &str) -> Decimal {
        text.parse().unwrap()
    }

    fn labels(values: &[TrendValue]) -> Vec<String> {
        values.iter().map(TrendValue::label).collect()
    }

    fn span(calendar: Calendar, range: Range, now: civil::DateTime) -> CalendarSpan {
        let now = TimeZone::UTC.to_timestamp(now).unwrap();
        calendar
            .span_at(range, "sold_at", Moment::of::<Timestamp>, now, TimeZone::UTC)
            .unwrap()
    }

    #[test]
    fn every_bucket_of_the_range_has_a_value() {
        let rows = [
            row(datetime(2026, 12, 2, 0, 0, 0, 0), 3.0, 3.0),
            row(datetime(2026, 12, 4, 0, 0, 0, 0), 1.0, 1.0),
        ];
        let days = span(
            calendar(Interval::Day),
            Range::Last(4),
            datetime(2026, 12, 4, 15, 0, 0, 0),
        );
        let values = days.fill(Function::Count, &rows).unwrap();
        let points: Vec<(String, f64, bool)> = values.iter().map(|v| (v.label(), v.aggregate, v.partial)).collect();
        assert_eq!(
            points,
            [
                ("2026-12-01".into(), 0.0, false),
                ("2026-12-02".into(), 3.0, false),
                ("2026-12-03".into(), 0.0, false),
                ("2026-12-04".into(), 1.0, true),
            ]
        );
    }

    #[test]
    fn a_week_adds_up_its_days_from_the_day_it_starts_on() {
        // Thursday the 3rd, Sunday the 6th and Monday the 7th of December 2026.
        let rows = [
            row(datetime(2026, 12, 3, 0, 0, 0, 0), 2.0, 2.0),
            row(datetime(2026, 12, 6, 0, 0, 0, 0), 1.0, 1.0),
            row(datetime(2026, 12, 7, 0, 0, 0, 0), 4.0, 4.0),
        ];
        let now = datetime(2026, 12, 7, 9, 0, 0, 0);

        let monday = span(week(Weekday::Monday), Range::Last(2), now);
        assert_eq!(monday.buckets().interval, Interval::Day);
        let values = monday.fill(Function::Count, &rows).unwrap();
        assert_eq!(labels(&values), ["2026-11-30", "2026-12-07"]);
        assert_eq!(values.iter().map(|v| v.aggregate).collect::<Vec<_>>(), [3.0, 4.0]);
        assert_eq!(values.iter().map(|v| v.partial).collect::<Vec<_>>(), [false, true]);

        let sunday = span(week(Weekday::Sunday), Range::Last(2), now);
        let values = sunday.fill(Function::Count, &rows).unwrap();
        assert_eq!(labels(&values), ["2026-11-29", "2026-12-06"]);
        assert_eq!(values.iter().map(|v| v.aggregate).collect::<Vec<_>>(), [2.0, 5.0]);
    }

    #[test]
    fn a_clock_keeps_its_offset_over_each_stretch_of_the_range() {
        let at = |text: &str| text.parse::<Timestamp>().unwrap();
        let of = |zone: &str, from: &str, to: &str| {
            stretches(&TimeZone::get(zone).unwrap(), at(from), at(to))
                .iter()
                .map(|stretch| (stretch.until.to_string(), stretch.offset))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            of("America/New_York", "2026-03-01T05:00:00Z", "2026-12-01T05:00:00Z"),
            [
                ("2026-03-08T07:00:00Z".into(), -18_000),
                ("2026-11-01T06:00:00Z".into(), -14_400),
                ("2026-12-01T05:00:00Z".into(), -18_000),
            ]
        );
        assert_eq!(
            of("Asia/Kolkata", "2026-03-01T00:00:00Z", "2026-12-01T00:00:00Z"),
            [("2026-12-01T00:00:00Z".into(), 19_800)]
        );
        assert!(of("UTC", "2026-03-01T00:00:00Z", "2026-12-01T00:00:00Z").is_empty());
    }

    #[test]
    fn a_column_without_a_time_zone_is_on_the_readers_clock() {
        let at = "2026-11-30T21:20:00Z".parse::<Timestamp>().unwrap();
        let zone = TimeZone::get("Asia/Kolkata").unwrap();
        let span = |interval, moment| {
            calendar(interval)
                .span_at(Range::Last(2), "sold_at", moment, at, zone.clone())
                .unwrap()
        };

        let days = span(Interval::Day, Moment::of::<civil::Date>).buckets();
        assert_eq!(days.within.from, Moment::Date(date(2026, 11, 30)));
        assert_eq!(days.within.to, Moment::Date(date(2026, 12, 2)));
        assert!(days.stretches.is_empty());

        let hours = span(Interval::Hour, Moment::of::<civil::DateTime>);
        assert_eq!(
            hours.buckets().within.from,
            Moment::DateTime(datetime(2026, 12, 1, 1, 0, 0, 0))
        );
        let values = hours
            .fill(Function::Count, &[row(datetime(2026, 12, 1, 2, 0, 0, 0), 5.0, 5.0)])
            .unwrap();
        assert_eq!(labels(&values), ["2026-11-30T19:30:00Z", "2026-11-30T20:30:00Z"]);
        assert_eq!(values[1].aggregate, 5.0);
    }

    #[test]
    fn a_weeks_average_weighs_each_day_by_its_rows() {
        let rows = [
            row(datetime(2026, 12, 1, 0, 0, 0, 0), 10.0, 1.0),
            row(datetime(2026, 12, 2, 0, 0, 0, 0), 4.0, 3.0),
        ];
        assert_eq!(combine(Function::Avg, rows.iter()), 5.5);
        assert_eq!(combine(Function::Min, rows.iter()), 4.0);
        assert_eq!(combine(Function::Max, rows.iter()), 10.0);
        assert_eq!(combine(Function::Sum, rows.iter()), 14.0);
    }

    #[test]
    fn a_weeks_average_of_a_decimal_column_divides_its_days_exact_sums_once() {
        let day = |day, sum: &str, count: f64| TrendRow {
            sum: Some(decimal(sum)),
            ..row(datetime(2026, 12, day, 0, 0, 0, 0), 0.0, count)
        };
        let rows = [day(1, "0.10", 1.0), day(2, "0.20", 2.0), day(3, "0", 0.0)];
        assert_eq!(combine(Function::Avg, rows.iter()), 0.1);
    }

    // `conformance/vectors/averages.json` holds the cases that every language's averages answer alike.
    #[test]
    fn a_decimal_average_rounds_a_tie_away_from_zero_at_the_scale_of_its_sum() {
        let vectors: serde_json::Value =
            serde_json::from_str(include_str!("../../../../conformance/vectors/averages.json"))
                .expect("the average vectors are JSON");
        let cases = vectors["cases"].as_array().expect("the average cases");
        assert!(!cases.is_empty());
        for case in cases {
            let text = |key: &str| case[key].as_str().expect("the sum and the average are text");
            let count = case["count"].as_i64().expect("the count is an integer");
            let average = decimal_average(Some(decimal(text("sum"))), count).map(|average| average.to_string());
            assert_eq!(average.as_deref(), Some(text("average")), "{case}");
        }
    }

    #[test]
    fn a_decimal_average_past_what_a_float_holds_keeps_every_digit() {
        let sum = decimal("18014398509481985.98");
        assert_eq!(decimal_average(Some(sum), 2), Some(decimal("9007199254740992.99")));
        assert_eq!(
            Number::Decimal.to_json(decimal_average(Some(decimal("18014398509481985.98")), 2)),
            serde_json::json!("9007199254740992.99")
        );
    }

    #[test]
    fn a_decimal_average_of_no_rows_is_none_rather_than_a_division_by_zero() {
        assert_eq!(decimal_average(Some(decimal("0")), 0), None);
        assert_eq!(decimal_average(None, 0), None);
        assert_eq!(decimal_average(None, 3), None);
    }

    #[test]
    fn months_and_years_are_labelled_by_their_first_day() {
        let rows = [row(datetime(2026, 11, 1, 0, 0, 0, 0), 2.0, 2.0)];
        let now = datetime(2026, 12, 3, 0, 0, 0, 0);
        let range = Range::Between(date(2026, 10, 15), date(2026, 12, 3));
        let months = span(calendar(Interval::Month), range, now);
        let values = months.fill(Function::Count, &rows).unwrap();
        assert_eq!(labels(&values), ["2026-10-01", "2026-11-01", "2026-12-01"]);
        assert_eq!(values[1].aggregate, 2.0);
        assert!(values[2].partial);

        let years = span(calendar(Interval::Year), Range::Last(2), now);
        let values = years.fill(Function::Count, &[]).unwrap();
        assert_eq!(labels(&values), ["2025-01-01", "2026-01-01"]);
    }

    #[test]
    fn a_range_of_days_past_holds_no_partial_bucket() {
        let range = Range::Between(date(2026, 11, 1), date(2026, 11, 3));
        let days = span(calendar(Interval::Day), range, datetime(2026, 12, 7, 0, 0, 0, 0));
        let values = days.fill(Function::Count, &[]).unwrap();
        assert_eq!(labels(&values), ["2026-11-01", "2026-11-02", "2026-11-03"]);
        assert!(values.iter().all(|value| !value.partial));
    }

    #[test]
    fn a_comparison_is_a_fraction_of_the_previous_value() {
        assert_eq!(change(&json!(112), &json!(100)), Some(0.12));
        assert_eq!(change(&json!("50"), &json!("100")), Some(-0.5));
        assert_eq!(change(&json!(3), &json!(0)), None);
        assert_eq!(change(&json!(3), &Value::Null), None);
        assert_eq!(change(&Value::Null, &json!(3)), None);
    }

    #[test]
    fn a_stat_formats_an_aggregate_that_arrives_as_text_as_a_number() {
        let sum = Number::Decimal.to_json(Some("19523.00".parse().unwrap()));
        assert_eq!(
            serde_json::to_value(stat("Revenue".into(), sum.clone())).unwrap(),
            json!({ "label": "Revenue", "value": "19523.00", "numeric": {} })
        );
        assert_eq!(
            serde_json::to_value(stat("Revenue".into(), sum).money("USD")).unwrap(),
            json!({ "label": "Revenue", "value": "19523.00", "numeric": { "currency": "USD" } })
        );
        assert_eq!(
            serde_json::to_value(stat("Orders".into(), json!(42))).unwrap(),
            json!({ "label": "Orders", "value": 42 })
        );
    }

    #[test]
    fn an_average_is_a_float_but_a_decimal_columns_and_a_count_a_whole_number() {
        use crate::model_column::fixtures::Post;

        assert_eq!(Aggregate::count().number, Number::Integer);
        assert_eq!(Aggregate::of(Function::Sum, Post::VIEWS).number, Number::Integer);
        assert_eq!(Aggregate::of(Function::Max, Post::SHARES).number, Number::Integer);
        assert_eq!(Aggregate::of(Function::Sum, Post::PRICE).number, Number::Decimal);
        assert_eq!(Aggregate::of(Function::Min, Post::RATING).number, Number::Float);
        assert_eq!(Aggregate::of(Function::Avg, Post::VIEWS).number, Number::Float);
        assert_eq!(Aggregate::of(Function::Avg, Post::PRICE).number, Number::Decimal);
    }

    #[test]
    fn an_integer_is_sent_as_text_past_what_a_javascript_number_holds_and_a_decimal_always() {
        let decimal = |text: &str| Some(text.parse::<Decimal>().unwrap());
        assert_eq!(Number::Integer.to_json(decimal("42")), serde_json::json!(42));
        assert_eq!(
            Number::Integer.to_json(decimal("9007199254740993")),
            serde_json::json!("9007199254740993")
        );
        assert_eq!(
            Number::Integer.to_json(decimal("36893488147419103230")),
            serde_json::json!("36893488147419103230")
        );
        assert_eq!(
            Number::Decimal.to_json(decimal("1250.50")),
            serde_json::json!("1250.50")
        );
        assert_eq!(Number::Decimal.to_json(None), Value::Null);
    }
}
