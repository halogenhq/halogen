//! Aggregates typed by their columns, in one shape, as laravel-trend's: the query, then the shape,
//! then the aggregate as the terminal call. A [`Stat`] of one value
//! (`Stat::of(query).sum(Order::total)`), a [`Trend`] of one per minute, hour, day, week, month or
//! year (`Trend::of(query, Post::published_at).per(Interval::Week).count()`), and a [`Partition`] of
//! one per related record (`Partition::of(query, Post::category_id).labels(Category::name).count()`),
//! so that adding up a column of text fails to compile.
//!
//! Every model runs them through [`Aggregates`], on its connection, with the SQL that reads alike
//! on PostgreSQL, MySQL, MariaDB and SQLite.

use std::marker::PhantomData;

use laravel::db::{AssertSqlSafe, Builder, Decode, Driver, Expr, col};
use laravel::model::Model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, ToSpan, Weekday, civil, tz::TimeZone};
use serde_json::Value;

use super::Stat;
use crate::form::to_wire;
use crate::i18n::Label;
use crate::model_column::{DateTime, HasKey, HasQuery, KeyOf, ModelColumn, Text, label_for};
use crate::resource::{BoxFuture, Labels};
use crate::schema::{Interval, StatComparison};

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
pub struct Aggregate {
    /// What it computes.
    pub function: Function,
    /// The column it computes over, or `*` for a count.
    pub column: &'static str,
    /// The kind of number its value is: an integer for a count, a float for an average but a
    /// `Decimal` one, and the column's own kind for a sum, a smallest or a largest value.
    pub number: Number,
}

impl Aggregate {
    fn count() -> Self {
        Self {
            function: Function::Count,
            column: "*",
            number: Number::Integer,
        }
    }

    fn of<M, C>(function: Function, column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        Self {
            function,
            column: column.name(),
            number: match (function, <C::Value as Summable>::NUMBER) {
                (Function::Avg, Number::Decimal) => Number::Decimal,
                (Function::Avg, _) => Number::Float,
                (_, number) => number,
            },
        }
    }
}

/// The rows of a [`Trend`]'s bucket, as [`Aggregates::trend`] reads them.
#[derive(Debug, Clone, PartialEq)]
pub struct TrendRow {
    /// The bucket's first moment, in UTC.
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
pub struct Within {
    /// The date column.
    pub date: &'static str,
    /// The first moment.
    pub from: Timestamp,
    /// The moment after the last, which no row reaches.
    pub to: Timestamp,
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

    /// The value of `aggregate` over `query`'s rows whose `date` column is at `from` or later and
    /// before `to`, per bucket of `interval`: each bucket that has a row, by its first moment in
    /// UTC. `interval` is never [`Interval::Week`], whose buckets Halogen adds up from their days.
    fn trend(
        query: Self::Query,
        aggregate: Aggregate,
        date: &'static str,
        interval: Interval,
        from: Timestamp,
        to: Timestamp,
    ) -> BoxFuture<'static, Vec<TrendRow>>;

    /// The value of `aggregate` over `query`'s rows per value of their `column`, a key of the related
    /// model that `labels` names, as one `GROUP BY` that joins the related model: each group's label
    /// and value, in the order of the labels. A row without a related record is left out.
    fn partition(
        query: Self::Query,
        aggregate: Aggregate,
        column: &'static str,
        labels: PartitionLabels,
    ) -> BoxFuture<'static, Vec<(String, f64)>>;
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

    fn trend(
        query: Builder<M>,
        aggregate: Aggregate,
        date: &'static str,
        interval: Interval,
        from: Timestamp,
        to: Timestamp,
    ) -> BoxFuture<'static, Vec<TrendRow>> {
        let meta = M::META;
        let (table, connection) = (meta.table, meta.connection);
        let date_column = date;
        let date = col(format!("{table}.{date}"));
        let column = col(format!("{table}.{}", aggregate.column));
        let exact = is_exact_average(aggregate);
        let (value, count) = match aggregate.function {
            Function::Count => (col("*").count(), col("*").count()),
            Function::Sum => (column.clone().sum(), column.count()),
            Function::Avg if exact => (column.clone().sum(), column.count()),
            Function::Avg => (column.clone().avg(), column.count()),
            Function::Min => (column.clone().min(), column.count()),
            Function::Max => (column.clone().max(), column.count()),
        };
        Box::pin(async move {
            let driver = match connection {
                Some(name) => laravel::db::connection(name)?,
                None => laravel::db::default_connection()?,
            }
            .driver();
            let time = [
                time_part(driver, table, date_column, "hour"),
                time_part(driver, table, date_column, "minute"),
            ];
            // From the first bucket's start up to, and without, the end of the last, in UTC as
            // Laravel stores times and its connections compare them, so that an index on the column
            // finds the rows: the functions read only the buckets.
            let query = query
                .unordered()
                .filter(date.clone().ge(from))
                .filter(date.clone().lt(to))
                .select_column(date.clone());
            let rows = match aggregate.number {
                Number::Float => buckets::<f64>(query, interval, time, date, value, count)
                    .await?
                    .into_iter()
                    .map(|(start, value, count)| TrendRow {
                        start,
                        value: value.unwrap_or_default(),
                        count: count as f64,
                        sum: None,
                    })
                    .collect(),
                Number::Integer | Number::Decimal => buckets::<Decimal>(query, interval, time, date, value, count)
                    .await?
                    .into_iter()
                    .map(|(start, value, count)| {
                        if exact {
                            TrendRow {
                                start,
                                value: to_f64(decimal_average(value.clone(), count)),
                                count: count as f64,
                                sum: Some(value.unwrap_or_default()),
                            }
                        } else {
                            TrendRow {
                                start,
                                value: to_f64(value),
                                count: count as f64,
                                sum: None,
                            }
                        }
                    })
                    .collect(),
            };
            Ok(rows)
        })
    }

    fn partition(
        query: Builder<M>,
        aggregate: Aggregate,
        column: &'static str,
        labels: PartitionLabels,
    ) -> BoxFuture<'static, Vec<(String, f64)>> {
        let table = M::META.table;
        let key = col(format!("{table}.{column}"));
        let label = col(format!("{}.{}", labels.table, labels.column));
        let related = col(format!("{}.{}", labels.table, labels.key));
        let target = col(format!("{table}.{}", aggregate.column));
        let exact = is_exact_average(aggregate);
        let (value, count) = match aggregate.function {
            Function::Count => (col("*").count(), col("*").count()),
            Function::Sum => (target.clone().sum(), target.count()),
            Function::Avg if exact => (target.clone().sum(), target.count()),
            Function::Avg => (target.clone().avg(), target.count()),
            Function::Min => (target.clone().min(), target.count()),
            Function::Max => (target.clone().max(), target.count()),
        };
        Box::pin(async move {
            let query = query
                .unordered()
                .select_column(key.clone())
                .join(labels.table, related.eq(key.clone()))
                .group_by([key, label.clone()])
                .order_by(label.clone().asc());
            let groups = match aggregate.number {
                Number::Float => groups::<f64>(query, label, value, count)
                    .await?
                    .into_iter()
                    .map(|(label, value, _)| (label, value.unwrap_or_default()))
                    .collect(),
                Number::Integer | Number::Decimal => groups::<Decimal>(query, label, value, count)
                    .await?
                    .into_iter()
                    .map(|(label, value, count)| {
                        if exact {
                            (label, to_f64(decimal_average(value, count)))
                        } else {
                            (label, to_f64(value))
                        }
                    })
                    .collect(),
            };
            Ok(groups)
        })
    }
}

/// `query`'s rows of the model's `table` that fall `within` its dates, or all of them without.
fn dated<Q>(table: &str, query: Builder<Q>, within: Option<Within>) -> Builder<Q> {
    let Some(Within { date, from, to }) = within else {
        return query;
    };
    let date = col(format!("{table}.{date}"));
    query.filter(date.clone().ge(from)).filter(date.lt(to))
}

/// Whether `aggregate` averages a `Decimal` column, which Halogen divides itself: laravel-rust's
/// `avg` casts to a float, which holds about 15 significant digits of an amount.
fn is_exact_average(aggregate: Aggregate) -> bool {
    aggregate.function == Function::Avg && aggregate.number == Number::Decimal
}

/// The average of a `Decimal` column whose `count` values add up to `sum`, divided in `Decimal` and
/// rounded half-even to the sum's scale, which is the column's on PostgreSQL and MySQL. SQLite
/// stores a decimal as an integer or a float, so there the scale is the stored values'. None
/// without a value, so that no division is by zero.
pub(crate) fn decimal_average(sum: Option<Decimal>, count: i64) -> Option<Decimal> {
    let sum = sum.filter(|_| count > 0)?;
    let scale = sum.fractional_digit_count().max(0);
    Some(round_half_even(&sum / Decimal::from(count), scale))
}

// laravel-rust's `Decimal::round` breaks a tie to the even digit in 0.3.0 and away from zero on its 0.x branch.
fn round_half_even(value: Decimal, scale: i64) -> Decimal {
    let toward_zero = value.with_scale(scale);
    let twice = &value + &value;
    // A tie lies halfway between two values of the scale, so its double is a value of the scale.
    if toward_zero == value || twice.with_scale(scale) != twice {
        return value.round(scale);
    }
    let away = (&twice - &toward_zero).with_scale(scale);
    let step = (&away - &toward_zero).abs();
    if (&toward_zero / (&step + &step)).is_integer() {
        toward_zero
    } else {
        away
    }
}

/// The exact average of `column`'s values among `query`'s rows, from their sum and their count, which
/// one query reads.
async fn exact_average(query: Builder, column: Expr) -> laravel::Result<Option<Decimal>> {
    let row: Option<(Option<Decimal>, Option<i64>)> = query
        .select((column.clone().sum().alias("total"), column.count().alias("rows")))
        .first()
        .await?;
    Ok(row.and_then(|(sum, count)| decimal_average(sum, count.unwrap_or_default())))
}

/// The float that a chart plots for `value`, 0 without one.
fn to_f64(value: Option<Decimal>) -> f64 {
    value.and_then(|value| value.to_f64()).unwrap_or_default()
}

/// The value of `aggregate` over `query`'s rows of the model's `table`.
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

/// The hour or the minute of `column` of `table`, as an integer: `Expr` reads a date's calendar parts
/// alone, so the driver's own function reads a time's.
fn time_part(driver: Driver, table: &str, column: &str, part: &str) -> Expr {
    let sql = match driver {
        Driver::Postgres => format!("extract({part} from \"{table}\".\"{column}\")::integer"),
        Driver::MySql | Driver::MariaDb => format!("{part}(`{table}`.`{column}`)"),
        Driver::Sqlite => {
            let format = if part == "hour" { "%H" } else { "%M" };
            format!("cast(strftime('{format}', \"{table}\".\"{column}\") as integer)")
        }
    };
    laravel::db::expr(laravel::db::raw!(AssertSqlSafe(sql)))
}

/// The rows of a trend's `query`, one per bucket of `interval` by its first moment: the calendar
/// date, its hour and minute, or its year and month, which `Expr::date`, `year` and `month` read
/// alike on every driver, each with the aggregate's value and its count of rows.
async fn buckets<T: Decode + Send + 'static>(
    query: Builder,
    interval: Interval,
    time: [Expr; 2],
    date: Expr,
    value: Expr,
    count: Expr,
) -> laravel::Result<Vec<(civil::DateTime, Option<T>, i64)>> {
    // Each bucket's parts, then the aggregate's value and its count of rows.
    type Rows<K, T> = Vec<(K, Option<T>, Option<i64>)>;
    type TwoPartRows<K, T> = Vec<(K, i64, Option<T>, Option<i64>)>;
    type ThreePartRows<K, T> = Vec<(K, i64, i64, Option<T>, Option<i64>)>;
    let (value, count) = (value.alias("aggregate"), count.alias("rows"));
    let [hour, minute] = time;
    let rows: Rows<civil::DateTime, T> = match interval {
        Interval::Minute => {
            let day = date.date();
            let rows: ThreePartRows<civil::Date, T> = query
                .select((
                    day.clone().alias("bucket"),
                    hour.clone().alias("hour"),
                    minute.clone().alias("minute"),
                    value,
                    count,
                ))
                .group_by([day, hour, minute])
                .get()
                .await?;
            rows.into_iter()
                .map(|(day, hour, minute, value, count)| {
                    Ok((day.at(hour.try_into()?, minute.try_into()?, 0, 0), value, count))
                })
                .collect::<laravel::Result<Vec<_>>>()?
        }
        Interval::Hour => {
            let day = date.date();
            let rows: TwoPartRows<civil::Date, T> = query
                .select((day.clone().alias("bucket"), hour.clone().alias("hour"), value, count))
                .group_by([day, hour])
                .get()
                .await?;
            rows.into_iter()
                .map(|(day, hour, value, count)| Ok((day.at(hour.try_into()?, 0, 0, 0), value, count)))
                .collect::<laravel::Result<Vec<_>>>()?
        }
        Interval::Day | Interval::Week => {
            let day = date.date();
            let rows: Rows<civil::Date, T> = query
                .select((day.clone().alias("bucket"), value, count))
                .group_by([day])
                .get()
                .await?;
            rows.into_iter()
                .map(|(day, value, count)| (day.at(0, 0, 0, 0), value, count))
                .collect()
        }
        Interval::Month => {
            let (year, month) = (date.clone().year(), date.month());
            let rows: TwoPartRows<i64, T> = query
                .select((year.clone().alias("year"), month.clone().alias("month"), value, count))
                .group_by([year, month])
                .get()
                .await?;
            rows.into_iter()
                .map(|(year, month, value, count)| {
                    let day = civil::Date::new(year.try_into()?, month.try_into()?, 1)?;
                    Ok((day.at(0, 0, 0, 0), value, count))
                })
                .collect::<laravel::Result<Vec<_>>>()?
        }
        Interval::Year => {
            let year = date.year();
            let rows: Rows<i64, T> = query
                .select((year.clone().alias("year"), value, count))
                .group_by([year])
                .get()
                .await?;
            rows.into_iter()
                .map(|(year, value, count)| {
                    Ok((civil::Date::new(year.try_into()?, 1, 1)?.at(0, 0, 0, 0), value, count))
                })
                .collect::<laravel::Result<Vec<_>>>()?
        }
    };
    Ok(rows
        .into_iter()
        .map(|(start, value, count)| (start, value, count.unwrap_or_default()))
        .collect())
}

/// The label, the value and the count of rows of each group of a partition's `query`.
async fn groups<T: Decode + Send + 'static>(
    query: Builder,
    label: Expr,
    value: Expr,
    count: Expr,
) -> laravel::Result<Vec<(String, Option<T>, i64)>> {
    let rows: Vec<(Option<String>, Option<T>, Option<i64>)> = query
        .select((label.alias("label"), value.alias("aggregate"), count.alias("rows")))
        .get()
        .await?;
    Ok(rows
        .into_iter()
        .map(|(label, value, count)| (label.unwrap_or_default(), value, count.unwrap_or_default()))
        .collect())
}

/// The aggregates of a query's rows that a [`Stat`] shows, which [`Stat::of`] starts: its label and
/// comparison, then the aggregate as the terminal call, which runs it:
/// `Stat::of(Order::query()).label("Revenue").sum(Order::total).await?`.
#[must_use = "a stat runs at its terminal call: `count`, `sum`, `avg`, `min` or `max`"]
pub struct StatAggregate<M: HasQuery> {
    query: M::Query,
    label: Option<String>,
    comparison: Option<Comparison<M>>,
}

impl<M: HasQuery> std::fmt::Debug for StatAggregate<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StatAggregate")
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

/// What a [`StatAggregate`] compares its value with: the same aggregate over the `days` before the
/// last `days` by the column `date`, over a copy of the stat's query.
struct Comparison<M: HasQuery> {
    date: &'static str,
    days: u32,
    copy: fn(&M::Query) -> M::Query,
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
        }
    }
}

impl<M: Aggregates> StatAggregate<M> {
    /// The stat's label, words or a catalog's key in the request's locale, which defaults to the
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
            days: days.max(1),
            copy: Clone::clone,
        });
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
    /// exactly and rounded half-even to the column's scale, and sent as text.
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
        let label = label_for(column.name());
        self.run(Aggregate::of(function, column), label)
    }

    /// Runs `aggregate`, labelled `label` unless the stat sets its own.
    fn run(self, aggregate: Aggregate, label: String) -> BoxFuture<'static, Stat> {
        let Self {
            query,
            label: set,
            comparison,
        } = self;
        let label = set.unwrap_or(label);
        Box::pin(async move {
            let Some(Comparison { date, days, copy }) = comparison else {
                let value = M::aggregate(query, aggregate, None).await?;
                return Ok(stat(label, zero_for_no_sum(aggregate, value)));
            };
            let now = laravel::now().timestamp();
            let start = now.checked_sub((i64::from(days) * 24).hours())?;
            let before = start.checked_sub((i64::from(days) * 24).hours())?;
            let previous = Within {
                date,
                from: before,
                to: start,
            };
            let previous = M::aggregate(copy(&query), aggregate, Some(previous)).await?;
            let value = M::aggregate(
                query,
                aggregate,
                Some(Within {
                    date,
                    from: start,
                    to: now,
                }),
            )
            .await?;
            let value = zero_for_no_sum(aggregate, value);
            let comparison = StatComparison {
                change: change(&value, &zero_for_no_sum(aggregate, previous)),
                days,
            };
            Ok(stat(label, value).comparison(comparison))
        })
    }
}

/// A stat of an aggregate's `value`, which the renderer formats as a number when it arrives as text.
fn stat(label: String, value: Value) -> Stat {
    let text = value.is_string();
    let stat = Stat::new(label, value);
    if text { stat.numeric() } else { stat }
}

/// SQL's SUM of no rows is NULL, where Laravel's `sum` is 0.
fn zero_for_no_sum(aggregate: Aggregate, value: Value) -> Value {
    match value {
        Value::Null if aggregate.function == Function::Sum => Value::from(0),
        value => value,
    }
}

/// How much `value` changed from `previous`, as a fraction of `previous`, which a number or the
/// text of one gives. None without a previous value to divide by.
fn change(value: &Value, previous: &Value) -> Option<f64> {
    let number = |value: &Value| value.as_f64().or_else(|| value.as_str()?.parse().ok());
    let (value, previous) = (number(value).unwrap_or(0.0), number(previous)?);
    (previous != 0.0).then(|| (value - previous) / previous.abs())
}

/// An aggregate of a query's rows per minute, hour, day, week, month or year of a date column, over
/// a range of them, which the aggregate as the terminal call computes:
/// `Trend::of(Post::query(), Post::created_at).per(Interval::Week).last(8).count().await?`.
///
/// Every bucket of the range has a value, `0` for one without rows, so that a chart's labels are
/// evenly spaced. The buckets follow the date column's time in UTC, as laravel-rust writes it, and
/// read alike on PostgreSQL, MySQL, MariaDB and SQLite.
#[must_use = "a trend runs at its terminal call: `count`, `sum`, `avg`, `min` or `max`"]
pub struct Trend<M: HasQuery> {
    query: M::Query,
    date: &'static str,
    interval: Interval,
    week_start: Weekday,
    range: Range,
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
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrendValue {
    /// The bucket's first moment, in UTC.
    pub start: civil::DateTime,
    /// How long the bucket spans.
    pub interval: Interval,
    /// The aggregate's value over the bucket's rows.
    pub aggregate: f64,
    /// Whether the bucket is still in progress, as today's is.
    pub partial: bool,
}

impl TrendValue {
    /// The bucket's label, which a chart's renderer writes in the page's locale: its first day in
    /// ISO 8601, as `2026-12-03`, or for a minute or an hour, its first moment, as
    /// `2026-12-03T10:00:00Z`.
    pub fn label(&self) -> String {
        match self.interval {
            Interval::Minute | Interval::Hour => format!("{}Z", self.start.strftime("%Y-%m-%dT%H:%M:%S")),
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
            interval: Interval::Day,
            week_start: Weekday::Monday,
            range: Range::Last(30),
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
            interval,
            week_start,
            range,
            ..
        } = self;
        Box::pin(async move {
            let calendar = Calendar { interval, week_start };
            let now = laravel::now().datetime();
            let (from, to) = calendar.range(range, now)?;
            // A week's rows come by day, which `fill` adds up into the week that holds the day.
            let grain = match interval {
                Interval::Week => Interval::Day,
                interval => interval,
            };
            let rows = M::trend(query, aggregate, date, grain, utc(from)?, utc(to)?).await?;
            calendar.fill(aggregate.function, from, to, now, &rows)
        })
    }
}

/// The time of `at`, a civil time in UTC.
fn utc(at: civil::DateTime) -> laravel::Result<Timestamp> {
    Ok(TimeZone::UTC.to_timestamp(at)?)
}

/// How a trend's buckets fall: their span, and the day that weeks start on.
#[derive(Debug, Clone, Copy)]
struct Calendar {
    interval: Interval,
    week_start: Weekday,
}

impl Calendar {
    /// The first moment of the bucket that holds `at`.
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

    /// The first moment of the bucket after the one that starts at `start`.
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

    /// The first moment of a trend's range, from the start of its first bucket, and the moment
    /// after its last, which no row of the range reaches.
    fn range(self, range: Range, now: civil::DateTime) -> laravel::Result<(civil::DateTime, civil::DateTime)> {
        match range {
            Range::Between(from, to) => Ok((self.start(from.at(0, 0, 0, 0)), to.tomorrow()?.at(0, 0, 0, 0))),
            Range::Last(count) => {
                let current = self.start(now);
                let mut first = current;
                for _ in 1..count {
                    first = self.start(first.checked_sub(1.nanosecond())?);
                }
                Ok((first, self.next(current)?))
            }
        }
    }

    /// A value for each bucket from `from` until `to`: the `function` of its rows, `0` for a bucket
    /// without one, and the bucket that holds `now` marked partial.
    fn fill(
        self,
        function: Function,
        from: civil::DateTime,
        to: civil::DateTime,
        now: civil::DateTime,
        rows: &[TrendRow],
    ) -> laravel::Result<Vec<TrendValue>> {
        let mut values = Vec::new();
        let mut start = from;
        while start < to {
            let next = self.next(start)?;
            let bucket = rows.iter().filter(|row| self.start(row.start) == start);
            values.push(TrendValue {
                start,
                interval: self.interval,
                aggregate: combine(function, bucket),
                partial: start <= now && now < next,
            });
            start = next;
        }
        Ok(values)
    }
}

/// The `function` of a bucket from its rows, which are its own, or for a week, its days'.
fn combine<'a>(function: Function, rows: impl Iterator<Item = &'a TrendRow>) -> f64 {
    let rows: Vec<&TrendRow> = rows.collect();
    if rows.is_empty() {
        return 0.0;
    }
    match function {
        Function::Count | Function::Sum => rows.iter().map(|row| row.value).sum(),
        Function::Min => rows.iter().map(|row| row.value).fold(f64::INFINITY, f64::min),
        Function::Max => rows.iter().map(|row| row.value).fold(f64::NEG_INFINITY, f64::max),
        // A `Decimal` column's days add up their exact sums, which divide once.
        Function::Avg if rows.iter().all(|row| row.sum.is_some()) => {
            let sum: Decimal = rows.iter().filter_map(|row| row.sum.as_ref()).sum();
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

/// An aggregate of a query's rows per related record, as one `GROUP BY` that joins the related
/// model for its labels, which the aggregate as the terminal call computes once the partition has
/// its labels: `Partition::of(posts, Post::category_id).labels(Category::name).count().await?`.
///
/// It groups by a foreign key, as a relationship select writes one, so that a label of a model whose
/// key the column can't hold fails to compile. A record without a related one is left out.
#[must_use = "a partition runs at its terminal call, once it has its labels"]
pub struct Partition<M: HasQuery, K, L = ()> {
    query: M::Query,
    column: &'static str,
    key: PhantomData<fn() -> K>,
    labels: L,
}

impl<M: HasQuery, K, L> std::fmt::Debug for Partition<M, K, L> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Partition")
            .field("column", &self.column)
            .finish_non_exhaustive()
    }
}

/// A group of a [`Partition`]: the related record's label, and the aggregate's value over its rows.
#[derive(Debug, Clone, PartialEq)]
pub struct PartitionValue {
    /// The related record's label.
    pub label: String,
    /// The aggregate's value over the group's rows.
    pub aggregate: f64,
}

impl<M: Aggregates, K> Partition<M, K> {
    /// The partition of `query`'s rows by `column`, a foreign key of their model, which
    /// [`labels`](Self::labels) labels by the related records.
    pub fn of<C: ModelColumn<M, Value = K>>(query: M::Query, column: C) -> Self {
        Self {
            query,
            column: column.name(),
            key: PhantomData,
            labels: (),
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
        }
    }
}

impl<M: Aggregates, K> Partition<M, K, PartitionLabels> {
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
        let groups = M::partition(self.query, aggregate, self.column, self.labels);
        Box::pin(async move {
            Ok(groups
                .await?
                .into_iter()
                .map(|(label, aggregate)| PartitionValue { label, aggregate })
                .collect())
        })
    }
}

#[cfg(test)]
mod tests {
    use laravel::time::civil::{date, datetime};
    use serde_json::json;

    use super::*;

    /// The output of a future that is ready at once, as the stand-in's aggregates are.
    fn ready<T>(future: impl Future<Output = T>) -> T {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match std::pin::pin!(future).poll(&mut context) {
            std::task::Poll::Ready(output) => output,
            std::task::Poll::Pending => panic!("the future isn't ready"),
        }
    }

    /// A stand-in model, whose aggregates are the value that its query holds.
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

        fn trend(
            _: GiftCards,
            _: Aggregate,
            _: &'static str,
            _: Interval,
            _: Timestamp,
            _: Timestamp,
        ) -> BoxFuture<'static, Vec<TrendRow>> {
            Box::pin(async { Ok(Vec::new()) })
        }

        fn partition(
            query: GiftCards,
            aggregate: Aggregate,
            column: &'static str,
            labels: PartitionLabels,
        ) -> BoxFuture<'static, Vec<(String, f64)>> {
            let label = format!(
                "{:?} of {column} by {}.{}",
                aggregate.function, labels.table, labels.column
            );
            Box::pin(async move { Ok(vec![(label, query.0.as_f64().unwrap_or_default())]) })
        }
    }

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
        assert_eq!(stat.comparison.map(|comparison| comparison.days), Some(1));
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
            [PartitionValue {
                label: "Sum of category_id by gift_cards.name".into(),
                aggregate: 3.0,
            }]
        );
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

    #[test]
    fn every_bucket_of_the_range_has_a_value() {
        let rows = [
            row(datetime(2026, 12, 2, 0, 0, 0, 0), 3.0, 3.0),
            row(datetime(2026, 12, 4, 0, 0, 0, 0), 1.0, 1.0),
        ];
        let (from, to) = (datetime(2026, 12, 1, 0, 0, 0, 0), datetime(2026, 12, 5, 0, 0, 0, 0));
        let now = datetime(2026, 12, 4, 15, 0, 0, 0);
        let values = calendar(Interval::Day)
            .fill(Function::Count, from, to, now, &rows)
            .unwrap();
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

        let monday = week(Weekday::Monday);
        let (from, to) = monday.range(Range::Last(2), now).unwrap();
        assert_eq!(
            (from, to),
            (datetime(2026, 11, 30, 0, 0, 0, 0), datetime(2026, 12, 14, 0, 0, 0, 0))
        );
        let values = monday.fill(Function::Count, from, to, now, &rows).unwrap();
        assert_eq!(labels(&values), ["2026-11-30", "2026-12-07"]);
        assert_eq!(values.iter().map(|v| v.aggregate).collect::<Vec<_>>(), [3.0, 4.0]);
        assert_eq!(values.iter().map(|v| v.partial).collect::<Vec<_>>(), [false, true]);

        let sunday = week(Weekday::Sunday);
        let (from, to) = sunday.range(Range::Last(2), now).unwrap();
        let values = sunday.fill(Function::Count, from, to, now, &rows).unwrap();
        assert_eq!(labels(&values), ["2026-11-29", "2026-12-06"]);
        assert_eq!(values.iter().map(|v| v.aggregate).collect::<Vec<_>>(), [2.0, 5.0]);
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

    #[test]
    fn a_decimal_average_is_rounded_half_even_to_the_scale_of_its_sum() {
        assert_eq!(decimal_average(Some(decimal("10.00")), 3), Some(decimal("3.33")));
        assert_eq!(decimal_average(Some(decimal("0.05")), 2), Some(decimal("0.02")));
        assert_eq!(decimal_average(Some(decimal("0.07")), 2), Some(decimal("0.04")));
        assert_eq!(decimal_average(Some(decimal("-0.05")), 2), Some(decimal("-0.02")));
        assert_eq!(decimal_average(Some(decimal("-0.07")), 2), Some(decimal("-0.04")));
        assert_eq!(
            decimal_average(Some(decimal("0.07")), 2).map(|average| average.to_string()),
            Some("0.04".into())
        );
        assert_eq!(decimal_average(Some(decimal("7")), 2), Some(decimal("4")));
        assert_eq!(decimal_average(Some(decimal("-10.00")), 4), Some(decimal("-2.50")));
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
    fn hours_and_minutes_are_labelled_by_their_first_moment_in_utc() {
        let now = datetime(2026, 12, 7, 10, 42, 30, 0);
        let hours = calendar(Interval::Hour);
        let (from, to) = hours.range(Range::Last(3), now).unwrap();
        let values = hours.fill(Function::Count, from, to, now, &[]).unwrap();
        assert_eq!(
            labels(&values),
            ["2026-12-07T08:00:00Z", "2026-12-07T09:00:00Z", "2026-12-07T10:00:00Z"]
        );

        let minutes = calendar(Interval::Minute);
        let (from, to) = minutes.range(Range::Last(2), now).unwrap();
        let values = minutes
            .fill(
                Function::Count,
                from,
                to,
                now,
                &[row(datetime(2026, 12, 7, 10, 42, 0, 0), 5.0, 5.0)],
            )
            .unwrap();
        assert_eq!(labels(&values), ["2026-12-07T10:41:00Z", "2026-12-07T10:42:00Z"]);
        assert_eq!(values[1].aggregate, 5.0);
    }

    #[test]
    fn months_and_years_are_labelled_by_their_first_day() {
        let rows = [row(datetime(2026, 11, 1, 0, 0, 0, 0), 2.0, 2.0)];
        let now = datetime(2026, 12, 3, 0, 0, 0, 0);
        let months = calendar(Interval::Month);
        let (from, to) = months
            .range(Range::Between(date(2026, 10, 15), date(2026, 12, 3)), now)
            .unwrap();
        let values = months.fill(Function::Count, from, to, now, &rows).unwrap();
        assert_eq!(labels(&values), ["2026-10-01", "2026-11-01", "2026-12-01"]);
        assert_eq!(values[1].aggregate, 2.0);
        assert!(values[2].partial);

        let years = calendar(Interval::Year);
        let (from, to) = years.range(Range::Last(2), now).unwrap();
        let values = years.fill(Function::Count, from, to, now, &[]).unwrap();
        assert_eq!(labels(&values), ["2025-01-01", "2026-01-01"]);
    }

    #[test]
    fn a_range_of_days_past_holds_no_partial_bucket() {
        let now = datetime(2026, 12, 7, 0, 0, 0, 0);
        let days = calendar(Interval::Day);
        let (from, to) = days
            .range(Range::Between(date(2026, 11, 1), date(2026, 11, 3)), now)
            .unwrap();
        let values = days.fill(Function::Count, from, to, now, &[]).unwrap();
        assert_eq!(labels(&values), ["2026-11-01", "2026-11-02", "2026-11-03"]);
        assert!(values.iter().all(|value| !value.partial));
    }

    #[test]
    fn a_comparison_is_a_fraction_of_the_previous_value() {
        assert_eq!(change(&json!(112), &json!(100)), Some(0.12));
        assert_eq!(change(&json!("50"), &json!("100")), Some(-0.5));
        assert_eq!(change(&json!(3), &json!(0)), None);
        assert_eq!(change(&json!(3), &Value::Null), None);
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
