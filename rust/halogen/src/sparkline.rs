//! What a sparkline column and a sparkline entry share: the trend of a relation's records, which one query reads for
//! every record of a page, and the values as they travel.

use std::any::TypeId;

use laravel::db::Builder;
use laravel::model::{ManyToMany, Model};
use serde_json::Value;

use crate::form::relation_name;
use crate::resource::{ErasedRecord, ModelQuery, RecordFn};
use crate::schema::Interval;
use crate::widgets::{Aggregate, Held, TrendTable, Trends};

/// The type of a [`SparklineColumn`](crate::table::SparklineColumn) or a
/// [`SparklineEntry`](crate::entries::SparklineEntry) that its `trend` makes, of the records that a
/// relation relates.
#[derive(Debug)]
pub struct Trended;

/// The query that a relation method returns, whose rows a sparkline's trend groups: laravel-rust's
/// `Builder<N>`, or a `ManyToMany` for a `#[belongs_to_many]` relation.
#[diagnostic::on_unimplemented(
    message = "a sparkline can't read a trend of `{Self}`",
    label = "expected a relation method, such as `Category::posts`"
)]
pub trait RelatedRows: Send + 'static {
    /// The table that holds the related records.
    fn table() -> &'static str;

    /// The name of their model's connection, or `None` for the default one.
    fn connection() -> Option<&'static str>;

    /// The query of one record's related records.
    fn into_query(self) -> ModelQuery;
}

impl<N: Model> RelatedRows for Builder<N> {
    fn table() -> &'static str {
        N::META.table
    }

    fn connection() -> Option<&'static str> {
        N::META.connection
    }

    fn into_query(self) -> ModelQuery {
        ModelQuery::new(self)
    }
}

impl<P: Model, N: Model, J: Send + 'static> RelatedRows for ManyToMany<P, N, J> {
    fn table() -> &'static str {
        N::META.table
    }

    fn connection() -> Option<&'static str> {
        N::META.connection
    }

    fn into_query(self) -> ModelQuery {
        ModelQuery::new((*self).clone())
    }
}

/// The trend of a relation's records that a sparkline draws.
pub struct RelatedTrend {
    relation: &'static str,
    related: TypeId,
    table: TrendTable,
    trends: Trends,
    query: RecordFn<ModelQuery>,
}

impl std::fmt::Debug for RelatedTrend {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RelatedTrend")
            .field("relation", &self.relation)
            .field("trends", &self.trends)
            .finish_non_exhaustive()
    }
}

impl RelatedTrend {
    pub(crate) fn new<M, R, Q, N>(relation: R, date: &'static str, moment: Held) -> Self
    where
        M: Send + Sync + 'static,
        R: Fn(&M) -> Q + Send + Sync + 'static,
        Q: RelatedRows,
        N: 'static,
    {
        Self {
            relation: relation_name::<R>(),
            related: TypeId::of::<N>(),
            table: TrendTable {
                table: Q::table(),
                connection: Q::connection(),
            },
            trends: Trends {
                aggregate: Aggregate::count(),
                date,
                moment,
                interval: Interval::Day,
                last: 30,
            },
            query: RecordFn::new(move |record: &M| relation(record).into_query()),
        }
    }

    pub(crate) fn relation(&self) -> &'static str {
        self.relation
    }

    pub(crate) fn related(&self) -> TypeId {
        self.related
    }

    pub(crate) fn trends_mut(&mut self) -> &mut Trends {
        &mut self.trends
    }

    /// The values of each of `records`, in their order, over the related records that `narrow` keeps.
    pub(crate) async fn values(
        &self,
        records: &[ErasedRecord<'_>],
        narrow: impl Fn(ModelQuery) -> ModelQuery,
    ) -> laravel::Result<Vec<Value>> {
        let queries = records.iter().map(|record| narrow(self.query.call(record))).collect();
        let trends = self.trends.of(self.table, queries).await?;
        Ok(trends.into_iter().map(|values| points(&values)).collect())
    }
}

// Whole numbers travel without a fraction, as every backend writes them. A line with a value that isn't a number has
// none.
fn points(values: &[f64]) -> Value {
    const WHOLE: f64 = 9_007_199_254_740_992.0;
    if values.iter().any(|value| !value.is_finite()) {
        return Value::Null;
    }
    let point = |value: &f64| match *value {
        value if value.fract() == 0.0 && value.abs() < WHOLE => Value::from(value as i64),
        value => Value::from(value),
    };
    Value::Array(values.iter().map(point).collect())
}

/// Writes `value`, what a `loaded` closure gave a record, as [`points`] does.
pub(crate) fn write_points(value: &mut Value) {
    if let Value::Array(values) = value {
        let numbers: Option<Vec<f64>> = values.iter().map(Value::as_f64).collect();
        *value = numbers.map_or(Value::Null, |numbers| points(&numbers));
    }
}

macro_rules! trend_setters {
    ($ty:ident) => {
        impl<M, N> $ty<M, N, $crate::sparkline::Trended> {
            fn aggregated(mut self, aggregate: $crate::widgets::Aggregate) -> Self {
                self.trends().aggregate = aggregate;
                self
            }

            fn trends(&mut self) -> &mut $crate::widgets::Trends {
                match &mut self.spec.source {
                    Source::Trend(trend) => trend.trends_mut(),
                    Source::Loaded(_) => unreachable!("`trend` alone makes a trended sparkline"),
                }
            }

            /// Draws how many related records each bucket holds, which is the default.
            pub fn count(self) -> Self {
                self.aggregated($crate::widgets::Aggregate::count())
            }

            /// Draws the sum of `column` over the related records of each bucket.
            pub fn sum<C>(self, column: C) -> Self
            where
                C: $crate::model_column::ModelColumn<N>,
                C::Value: $crate::widgets::Summable,
            {
                self.aggregated($crate::widgets::Aggregate::of(
                    $crate::widgets::Function::Sum,
                    column,
                ))
            }

            /// Draws the average of `column` over the related records of each bucket.
            pub fn avg<C>(self, column: C) -> Self
            where
                C: $crate::model_column::ModelColumn<N>,
                C::Value: $crate::widgets::Summable,
            {
                self.aggregated($crate::widgets::Aggregate::of(
                    $crate::widgets::Function::Avg,
                    column,
                ))
            }

            /// Draws the smallest value of `column` among the related records of each bucket.
            pub fn min<C>(self, column: C) -> Self
            where
                C: $crate::model_column::ModelColumn<N>,
                C::Value: $crate::widgets::Summable,
            {
                self.aggregated($crate::widgets::Aggregate::of(
                    $crate::widgets::Function::Min,
                    column,
                ))
            }

            /// Draws the largest value of `column` among the related records of each bucket.
            pub fn max<C>(self, column: C) -> Self
            where
                C: $crate::model_column::ModelColumn<N>,
                C::Value: $crate::widgets::Summable,
            {
                self.aggregated($crate::widgets::Aggregate::of(
                    $crate::widgets::Function::Max,
                    column,
                ))
            }

            /// Buckets the related records per `interval`, a day unless set. A week starts on Monday, and
            /// a day at midnight in the time zone that the page shows its dates in, as a
            /// [`Trend`](crate::widgets::Trend)'s does.
            pub fn per(mut self, interval: $crate::schema::Interval) -> Self {
                self.trends().interval = interval;
                self
            }

            /// Draws the last `count` buckets, the current one included: the last 30 unless set. A bucket
            /// without records is `0`.
            pub fn last(mut self, count: u32) -> Self {
                self.trends().last = count.max(1);
                self
            }
        }
    };
}

pub(crate) use trend_setters;

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn whole_points_travel_without_a_fraction_and_a_line_holds_numbers_alone() {
        assert_eq!(points(&[2.0, 0.0, 1.5]).to_string(), "[2,0,1.5]");
        assert_eq!(points(&[1.0, f64::NAN]), Value::Null);
        for (loaded, written) in [
            (json!([3.0, 4.5]), "[3,4.5]"),
            (json!([3.0, null]), "null"),
            (json!([]), "[]"),
            (Value::Null, "null"),
        ] {
            let mut value = loaded;
            write_points(&mut value);
            assert_eq!(value.to_string(), written);
        }
    }
}
