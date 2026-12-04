//! Aggregates typed by their columns: a [`Stat`]'s count or sum, and a [`Trend`] of one per day,
//! month or year, so that adding up a column of text fails to compile.
//!
//! `halogen` builds without a database driver, so the host runs the queries: the
//! [`columns!`](crate::columns) line next to a model implements [`Aggregates`] for it.

use std::future::{Future, IntoFuture};
use std::marker::PhantomData;
use std::pin::Pin;

use laravel::numeric::Decimal;
use laravel::str::Str;
use laravel::time::{ToSpan, civil};
use serde::Serialize;
use serde_json::Value;

use super::Stat;
use crate::form::to_wire;
use crate::model_column::{DateTime, HasQuery, ModelColumn, label_for};
use crate::resource::BoxFuture;

/// A column type that a [`Stat`] or a [`Trend`] can add up, average, or take the smallest or largest
/// value of: an integer, a float or a `Decimal`, or an `Option` of one.
#[diagnostic::on_unimplemented(
    message = "a stat or a trend can't add up a column of type `{Self}`",
    label = "this column isn't a number",
    note = "`sum`, `avg`, `min` and `max` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `count` counts the rows of any query"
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
    /// The kind of number its value is: an integer for a count, a float for an average, and the
    /// column's own kind for a sum, a smallest or a largest value.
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
            number: match function {
                Function::Avg => Number::Float,
                _ => <C::Value as Summable>::NUMBER,
            },
        }
    }
}

/// How a [`Trend`] buckets its rows: by calendar day, month or year of its date column.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Interval {
    /// By calendar day.
    #[default]
    Day,
    /// By calendar month.
    Month,
    /// By calendar year.
    Year,
}

impl Interval {
    /// The first day of the bucket that holds `date`.
    fn start(self, date: civil::Date) -> civil::Date {
        match self {
            Self::Day => date,
            Self::Month => date.first_of_month(),
            Self::Year => date.first_of_year(),
        }
    }

    /// The first day of the bucket after the one that starts on `date`.
    fn next(self, date: civil::Date) -> laravel::Result<civil::Date> {
        let step = match self {
            Self::Day => 1.day(),
            Self::Month => 1.month(),
            Self::Year => 1.year(),
        };
        Ok(date.checked_add(step)?)
    }

    /// The label of the bucket that starts on `date`: `2026-12-03`, `2026-12` or `2026`.
    fn label(self, date: civil::Date) -> String {
        match self {
            Self::Day => date.to_string(),
            Self::Month => format!("{:04}-{:02}", date.year(), date.month()),
            Self::Year => format!("{:04}", date.year()),
        }
    }
}

/// A model whose queries Halogen's stats and trends aggregate. The host's
/// [`columns!`](crate::columns) line implements it with the database driver, which `halogen` builds
/// without.
pub trait Aggregates: HasQuery {
    /// A query of all of the model's records.
    fn query() -> Self::Query;

    /// The value of `aggregate` over `query`'s rows: a number, or `null` when there is no row to add
    /// up.
    fn aggregate(query: Self::Query, aggregate: Aggregate) -> BoxFuture<'static, Value>;

    /// The value of `aggregate` over `query`'s rows whose `date` column falls between `from` and `to`,
    /// both included, per `interval`: each bucket that has a row, by its first day.
    fn trend(
        query: Self::Query,
        aggregate: Aggregate,
        date: &'static str,
        interval: Interval,
        from: civil::Date,
        to: civil::Date,
    ) -> BoxFuture<'static, Vec<(civil::Date, f64)>>;
}

/// A [`Stat`] whose value is an aggregate of a model's records, which awaiting it computes:
/// `Stat::sum(Order::total).label("Revenue").await?`.
#[must_use = "a stat's aggregate runs when it is awaited"]
pub struct StatAggregate<M: HasQuery> {
    query: Option<M::Query>,
    aggregate: Aggregate,
    label: String,
}

impl Stat {
    /// The number of the model's records.
    pub fn count<M: Aggregates>() -> StatAggregate<M> {
        let model = std::any::type_name::<M>().rsplit("::").next().unwrap_or_default();
        StatAggregate {
            query: None,
            aggregate: Aggregate::count(),
            label: model.plural().title(),
        }
    }

    /// The sum of `column` over the model's records, `0` when there are none, as Laravel's `sum`.
    pub fn sum<M: Aggregates, C>(column: C) -> StatAggregate<M>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        StatAggregate::of(Function::Sum, column)
    }

    /// The average of `column` over the model's records.
    pub fn avg<M: Aggregates, C>(column: C) -> StatAggregate<M>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        StatAggregate::of(Function::Avg, column)
    }

    /// The smallest value of `column` among the model's records.
    pub fn min<M: Aggregates, C>(column: C) -> StatAggregate<M>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        StatAggregate::of(Function::Min, column)
    }

    /// The largest value of `column` among the model's records.
    pub fn max<M: Aggregates, C>(column: C) -> StatAggregate<M>
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        StatAggregate::of(Function::Max, column)
    }
}

impl<M: Aggregates> StatAggregate<M> {
    fn of<C>(function: Function, column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        let label = label_for(column.name());
        Self {
            query: None,
            aggregate: Aggregate::of(function, column),
            label,
        }
    }

    /// Aggregates the records of `query` rather than all of the model's, such as those of the
    /// user's scope, [`Context::scope`](super::Context::scope).
    pub fn query(mut self, query: M::Query) -> Self {
        self.query = Some(query);
        self
    }

    /// The stat's label, which defaults to the column's name, or for a count, the model's in plural.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl<M: Aggregates> IntoFuture for StatAggregate<M> {
    type Output = laravel::Result<Stat>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        let query = self.query.unwrap_or_else(M::query);
        let function = self.aggregate.function;
        let value = M::aggregate(query, self.aggregate);
        Box::pin(async move {
            // SQL's SUM of no rows is NULL, where Laravel's `sum` is 0.
            let value = match value.await? {
                Value::Null if function == Function::Sum => Value::from(0),
                value => value,
            };
            Ok(Stat::new(self.label, value))
        })
    }
}

/// An aggregate of a model's records per day, month or year of a date column, over a range of
/// them, which awaiting it computes: `Trend::count(Post::query(), Post::created_at).per(Interval::Day).last(30).await?`.
///
/// Every bucket of the range has a value, `0` for one without rows, so that a chart's labels are
/// evenly spaced. The buckets follow the date column's calendar date as the database reads it, which
/// is the same on PostgreSQL, MySQL and SQLite for the UTC times that laravel-rust writes.
#[must_use = "a trend runs when it is awaited"]
pub struct Trend<M: HasQuery> {
    query: M::Query,
    aggregate: Aggregate,
    date: &'static str,
    interval: Interval,
    range: Range,
    model: PhantomData<fn() -> M>,
}

#[derive(Debug, Clone, Copy)]
enum Range {
    Last(u32),
    Between(civil::Date, civil::Date),
}

/// A bucket of a [`Trend`]: its label, such as `2026-12-03`, and the aggregate's value.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TrendValue {
    /// The bucket's label, such as `2026-12-03`, `2026-12` or `2026`.
    pub date: String,
    /// The aggregate's value over the bucket's rows.
    pub aggregate: f64,
}

impl<M: Aggregates> Trend<M> {
    fn new<D>(query: M::Query, date: D, aggregate: Aggregate) -> Self
    where
        D: ModelColumn<M>,
        D::Value: DateTime,
    {
        Self {
            query,
            aggregate,
            date: date.name(),
            interval: Interval::Day,
            range: Range::Last(30),
            model: PhantomData,
        }
    }

    /// The number of `query`'s rows per bucket of `date`.
    pub fn count<D>(query: M::Query, date: D) -> Self
    where
        D: ModelColumn<M>,
        D::Value: DateTime,
    {
        Self::new(query, date, Aggregate::count())
    }

    /// The sum of `column` over `query`'s rows per bucket of `date`.
    pub fn sum<D, C>(query: M::Query, date: D, column: C) -> Self
    where
        D: ModelColumn<M>,
        D::Value: DateTime,
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        Self::new(query, date, Aggregate::of(Function::Sum, column))
    }

    /// The average of `column` over `query`'s rows per bucket of `date`.
    pub fn avg<D, C>(query: M::Query, date: D, column: C) -> Self
    where
        D: ModelColumn<M>,
        D::Value: DateTime,
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        Self::new(query, date, Aggregate::of(Function::Avg, column))
    }

    /// The smallest value of `column` among `query`'s rows per bucket of `date`.
    pub fn min<D, C>(query: M::Query, date: D, column: C) -> Self
    where
        D: ModelColumn<M>,
        D::Value: DateTime,
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        Self::new(query, date, Aggregate::of(Function::Min, column))
    }

    /// The largest value of `column` among `query`'s rows per bucket of `date`.
    pub fn max<D, C>(query: M::Query, date: D, column: C) -> Self
    where
        D: ModelColumn<M>,
        D::Value: DateTime,
        C: ModelColumn<M>,
        C::Value: Summable,
    {
        Self::new(query, date, Aggregate::of(Function::Max, column))
    }

    /// Buckets the rows per `interval`, a day unless set.
    pub fn per(mut self, interval: Interval) -> Self {
        self.interval = interval;
        self
    }

    /// The last `count` buckets, today's included: the last 30 days unless set.
    pub fn last(mut self, count: u32) -> Self {
        self.range = Range::Last(count.max(1));
        self
    }

    /// The buckets from the one of `from` to the one of `to`, both included.
    pub fn between(mut self, from: civil::Date, to: civil::Date) -> Self {
        self.range = Range::Between(from.min(to), from.max(to));
        self
    }
}

impl<M: Aggregates> IntoFuture for Trend<M> {
    type Output = laravel::Result<Vec<TrendValue>>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        let interval = self.interval;
        let range = buckets(interval, self.range);
        Box::pin(async move {
            let (from, to) = range?;
            let rows = M::trend(self.query, self.aggregate, self.date, interval, from, to).await?;
            fill(interval, from, to, &rows)
        })
    }
}

/// The first and last day of a trend's range, from the start of its first bucket.
fn buckets(interval: Interval, range: Range) -> laravel::Result<(civil::Date, civil::Date)> {
    let (from, to) = match range {
        Range::Between(from, to) => (from, to),
        Range::Last(count) => {
            let today = laravel::time::today();
            let back = i64::from(count - 1);
            let from = match interval {
                Interval::Day => today.checked_sub(back.days())?,
                Interval::Month => today.first_of_month().checked_sub(back.months())?,
                Interval::Year => today.first_of_year().checked_sub(back.years())?,
            };
            (from, today)
        }
    };
    Ok((interval.start(from), to))
}

/// A value for each bucket from `from` to `to`: its row's, or `0` for a bucket without one.
fn fill(
    interval: Interval,
    from: civil::Date,
    to: civil::Date,
    rows: &[(civil::Date, f64)],
) -> laravel::Result<Vec<TrendValue>> {
    let mut values = Vec::new();
    let mut bucket = from;
    while bucket <= to {
        let aggregate = rows
            .iter()
            .find(|(date, _)| interval.start(*date) == bucket)
            .map_or(0.0, |(_, value)| *value);
        values.push(TrendValue {
            date: interval.label(bucket),
            aggregate,
        });
        bucket = interval.next(bucket)?;
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use laravel::time::civil::date;

    use super::*;

    #[test]
    fn every_bucket_of_the_range_has_a_value() {
        let rows = [(date(2026, 12, 2), 3.0), (date(2026, 12, 4), 1.0)];
        let values = fill(Interval::Day, date(2026, 12, 1), date(2026, 12, 4), &rows).unwrap();
        let points: Vec<(&str, f64)> = values.iter().map(|v| (v.date.as_str(), v.aggregate)).collect();
        assert_eq!(
            points,
            [
                ("2026-12-01", 0.0),
                ("2026-12-02", 3.0),
                ("2026-12-03", 0.0),
                ("2026-12-04", 1.0)
            ]
        );
    }

    #[test]
    fn months_and_years_are_labelled_by_their_first_day() {
        let rows = [(date(2026, 11, 1), 2.0)];
        let months = fill(Interval::Month, date(2026, 10, 1), date(2026, 12, 3), &rows).unwrap();
        assert_eq!(
            months.iter().map(|v| v.date.as_str()).collect::<Vec<_>>(),
            ["2026-10", "2026-11", "2026-12"]
        );
        assert_eq!(months[1].aggregate, 2.0);

        let years = fill(Interval::Year, date(2025, 1, 1), date(2026, 6, 1), &[]).unwrap();
        assert_eq!(
            years.iter().map(|v| v.date.as_str()).collect::<Vec<_>>(),
            ["2025", "2026"]
        );
    }

    #[test]
    fn a_range_starts_at_its_first_bucket() {
        let range = Range::Between(date(2026, 3, 15), date(2026, 5, 2));
        assert_eq!(
            buckets(Interval::Month, range).unwrap(),
            (date(2026, 3, 1), date(2026, 5, 2))
        );
        assert_eq!(
            buckets(Interval::Year, range).unwrap(),
            (date(2026, 1, 1), date(2026, 5, 2))
        );
    }

    #[test]
    fn an_average_is_a_float_and_a_count_a_whole_number() {
        use crate::model_column::fixtures::Post;

        assert_eq!(Aggregate::count().number, Number::Integer);
        assert_eq!(Aggregate::of(Function::Sum, Post::VIEWS).number, Number::Integer);
        assert_eq!(Aggregate::of(Function::Max, Post::SHARES).number, Number::Integer);
        assert_eq!(Aggregate::of(Function::Sum, Post::PRICE).number, Number::Decimal);
        assert_eq!(Aggregate::of(Function::Min, Post::RATING).number, Number::Float);
        assert_eq!(Aggregate::of(Function::Avg, Post::VIEWS).number, Number::Float);
        assert_eq!(Aggregate::of(Function::Avg, Post::PRICE).number, Number::Float);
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
