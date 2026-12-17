use laravel::validation::InvalidInput;
use serde_json::Value;

use super::ResourceEngine;
use super::columns::ColumnKind;
use super::list::client_query;
use super::model::ModelFacts;
use super::query::ModelQuery;
use super::search::filtered;
use crate::macro_support::validate_filters;
use crate::resource::{BoxFuture, TableQuery};
use crate::schema::{Interval, StatComparison};
use crate::table::TableSpec;
use crate::trace::Trace;
use crate::widgets::{
    Aggregate, Function, Groups, OTHER, PartitionValue, TrendValue, arranged, compared, last_buckets, zero_for_no_sum,
};

/// What [`ResourceReads::aggregate`](crate::macro_support::ResourceReads::aggregate) computes over the
/// records of a list, by the names of their columns, as a typed [`Stat`](crate::widgets::Stat),
/// [`Trend`](crate::widgets::Trend) or [`Partition`](crate::widgets::Partition) does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aggregation {
    /// What it computes.
    pub function: Function,
    /// The column that it computes over, which a count takes none of.
    pub column: Option<String>,
    /// How it splits the records.
    pub split: Split,
}

/// How an [`Aggregation`] splits the records that it computes over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Split {
    /// It doesn't: one value over them all.
    Whole,
    /// The records whose `date` falls within the last `days`, compared with those of the `days`
    /// before them.
    Recent {
        /// A date column.
        date: String,
        /// How many days each period spans.
        days: u32,
    },
    /// The last `last` buckets of `interval` of `date`, the current one included.
    Time {
        /// A date column.
        date: String,
        /// How long each bucket spans.
        interval: Interval,
        /// How many buckets.
        last: u32,
    },
    /// A group per value of `by`, a column whose type has options or is a `bool`.
    Values {
        /// The column.
        by: String,
    },
}

/// What an [`Aggregation`] computed.
#[derive(Debug, Clone, PartialEq)]
pub enum Aggregated {
    /// One value, `null` without any but for a count and a sum, which are `0`, with how it compares
    /// with the days before for a [`Split::Recent`].
    Figure {
        /// The value, as a [`Stat`](crate::widgets::Stat)'s.
        value: Value,
        /// How it compares.
        comparison: Option<StatComparison>,
    },
    /// The value of each bucket.
    Trend(Vec<TrendValue>),
    /// The value of each group, in the order of the column's values, then "Other".
    Groups(Vec<PartitionValue>),
}

/// What `aggregation` computes over the records that `query`'s search, filters and tab match, for the
/// engine's viewer, by the names of the columns that the table shows them, but those of `withheld`.
/// A name that the table doesn't show them, or whose type the aggregate can't read, is an
/// [`InvalidInput`] under `column`, `date` or `by`.
pub fn aggregate<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    query: TableQuery,
    aggregation: Aggregation,
    withheld: Vec<&'static str>,
) -> BoxFuture<'a, Aggregated> {
    Box::pin(async move {
        let trace = Trace::new(engine.slug(), "index");
        engine.authorize_view_any(trace).await?;
        let table = engine.viewer().table(engine.table()).await?;
        let table = table.without(&withheld);
        let named = Named::of(engine.model(), &table, &aggregation)?;
        let query = client_query(&table, validate_filters(&table, query).await?);
        let (matching, _) = filtered(&*engine, &table, &query).await?;
        trace.query(run(&*engine, matching, named)).await
    })
}

// An aggregation whose names are columns of the model that the viewer sees, of the types that it reads.
struct Named {
    aggregate: Aggregate,
    split: NamedSplit,
}

enum NamedSplit {
    Whole,
    Recent {
        date: &'static str,
        days: u32,
    },
    Time {
        date: &'static str,
        interval: Interval,
        last: u32,
    },
    Values {
        by: &'static str,
        groups: Groups,
        key: super::columns::Decoded,
    },
}

impl Named {
    fn of(model: &ModelFacts, table: &TableSpec, aggregation: &Aggregation) -> laravel::Result<Self> {
        let mut invalid = InvalidInput::new();
        let seen = |name: &str| {
            table
                .iter_columns()
                .any(|column| column.name() == name)
                .then(|| model.aggregated_column(name))
                .flatten()
        };
        let column = |field: &str, name: &str, invalid: &mut InvalidInput| {
            let found = seen(name);
            if found.is_none() {
                invalid.add(
                    field,
                    format!("These records have no column `{name}` that you may read."),
                );
            }
            found
        };
        let function = aggregation.function;
        let aggregate = match (function, aggregation.column.as_deref()) {
            (Function::Count, None) => Some(Aggregate::count()),
            (Function::Count, Some(_)) => {
                invalid.add("column", "`count` counts the records, and takes no column.");
                None
            }
            (_, None) => {
                invalid.add("column", format!("`{}` takes a number column.", function.name()));
                None
            }
            (_, Some(name)) => match column("column", name, &mut invalid) {
                Some((name, ColumnKind::Number(number))) => Some(Aggregate::over(function, name, number)),
                Some(_) => {
                    invalid.add(
                        "column",
                        format!("`{name}` isn't a number column, which `{}` takes.", function.name()),
                    );
                    None
                }
                None => None,
            },
        };
        let date = |name: &str, invalid: &mut InvalidInput| match column("date", name, invalid) {
            Some((name, ColumnKind::Date)) => Some(name),
            Some(_) => {
                invalid.add("date", format!("`{name}` isn't a date column."));
                None
            }
            None => None,
        };
        let split = match &aggregation.split {
            Split::Whole => Some(NamedSplit::Whole),
            Split::Recent { date: name, days } => date(name, &mut invalid).map(|date| NamedSplit::Recent {
                date,
                days: (*days).max(1),
            }),
            Split::Time {
                date: name,
                interval,
                last,
            } => date(name, &mut invalid).map(|date| NamedSplit::Time {
                date,
                interval: *interval,
                last: (*last).max(1),
            }),
            Split::Values { by } => match column("by", by, &mut invalid) {
                Some((by, ColumnKind::Grouped(groups, key))) => Some(NamedSplit::Values { by, groups, key }),
                Some(_) => {
                    invalid.add("by", format!("`{by}` has neither options nor `true` and `false`."));
                    None
                }
                None => None,
            },
        };
        match (aggregate, split) {
            (Some(aggregate), Some(split)) if invalid.is_empty() => Ok(Self { aggregate, split }),
            _ => Err(invalid.into()),
        }
    }
}

async fn run(engine: &dyn ResourceEngine, matching: ModelQuery, named: Named) -> laravel::Result<Aggregated> {
    let (model, aggregate) = (engine.model(), named.aggregate);
    Ok(match named.split {
        NamedSplit::Whole => Aggregated::Figure {
            value: zero_for_no_sum(aggregate, model.aggregate(matching, aggregate, None).await?),
            comparison: None,
        },
        NamedSplit::Recent { date, days } => {
            let (value, comparison) = compared(aggregate, date, days, |within| {
                model.aggregate(matching.clone(), aggregate, Some(within))
            })
            .await?;
            Aggregated::Figure {
                value,
                comparison: Some(comparison),
            }
        }
        NamedSplit::Time { date, interval, last } => {
            let buckets = last_buckets(interval, last, aggregate.function, |grain, from, to| {
                model.trend(matching, aggregate, date, grain, from, to)
            });
            Aggregated::Trend(buckets.await?)
        }
        NamedSplit::Values { by, groups, key } => {
            let rows = model.group(matching, aggregate, by, key).await?;
            let viewer = engine.viewer();
            let named = groups.named(|key| viewer.trans(key, &[])).await?;
            let (mut groups, other) = arranged(aggregate.function, rows, &named);
            if let Some(aggregate) = other {
                let label = viewer.trans(OTHER, &[]).await?;
                groups.push(PartitionValue { label, aggregate });
            }
            Aggregated::Groups(groups)
        }
    })
}

#[cfg(test)]
mod tests {
    use laravel::validation::InvalidInput;

    use super::super::columns::{
        ColumnFact, ColumnType, DateColumn as _, GroupedColumn as _, NumberColumn as _, OtherColumn as _, Searched,
    };
    use super::super::conditions::untyped;
    use super::super::fixtures::Article;
    use super::*;
    use crate::table::{Table, TextColumn};

    macro_rules! fact {
        ($column:ident) => {{
            let of = ColumnType::of(&Article::$column);
            ColumnFact::new(stringify!($column), false, untyped, Searched::Nothing).kind((&&&&&&of).kind())
        }};
    }

    fn faults(function: Function, column: Option<&str>, split: Split) -> Vec<(String, Vec<String>)> {
        let model = ModelFacts::of(Article::query).columns(vec![
            fact!(votes),
            fact!(title),
            fact!(is_featured),
            fact!(deleted_at),
            fact!(author_id),
        ]);
        // `author_id` is a column of the model that the table doesn't show.
        let table = TableSpec::from(Table::<Article>::new().columns((
            TextColumn::new(Article::votes),
            TextColumn::new(Article::title),
            TextColumn::new(Article::is_featured),
            TextColumn::new(Article::deleted_at),
        )));
        let aggregation = Aggregation {
            function,
            column: column.map(str::to_owned),
            split,
        };
        match Named::of(&model, &table, &aggregation) {
            Ok(_) => Vec::new(),
            Err(error) => {
                let invalid = error.downcast_ref::<InvalidInput>().expect("an invalid input");
                invalid.errors().clone().into_iter().collect()
            }
        }
    }

    fn by(column: &str) -> Split {
        Split::Values { by: column.to_owned() }
    }

    fn daily(date: &str) -> Split {
        Split::Time {
            date: date.to_owned(),
            interval: Interval::Day,
            last: 7,
        }
    }

    #[test]
    fn a_name_of_a_shown_column_of_the_right_type_resolves() {
        assert!(faults(Function::Sum, Some("votes"), Split::Whole).is_empty());
        assert!(faults(Function::Count, None, daily("deleted_at")).is_empty());
        assert!(faults(Function::Avg, Some("votes"), by("is_featured")).is_empty());
        let recent = Split::Recent {
            date: "deleted_at".to_owned(),
            days: 30,
        };
        assert!(faults(Function::Max, Some("votes"), recent).is_empty());
    }

    #[test]
    fn a_column_that_the_table_doesnt_show_is_refused_as_one_that_doesnt_exist() {
        let unknown = |name: &str| vec![format!("These records have no column `{name}` that you may read.")];
        assert_eq!(
            faults(Function::Sum, Some("author_id"), by("fee")),
            [
                ("column".to_owned(), unknown("author_id")),
                ("by".to_owned(), unknown("fee")),
            ]
        );
    }

    #[test]
    fn a_column_of_the_wrong_type_is_refused_where_it_is_named() {
        assert_eq!(
            faults(Function::Sum, Some("title"), daily("votes")),
            [
                (
                    "column".to_owned(),
                    vec!["`title` isn't a number column, which `sum` takes.".to_owned()]
                ),
                ("date".to_owned(), vec!["`votes` isn't a date column.".to_owned()]),
            ]
        );
        assert_eq!(
            faults(Function::Count, None, by("votes")),
            [(
                "by".to_owned(),
                vec!["`votes` has neither options nor `true` and `false`.".to_owned()]
            )]
        );
    }

    #[test]
    fn a_count_takes_no_column_and_every_other_aggregate_one() {
        assert_eq!(
            faults(Function::Count, Some("votes"), Split::Whole),
            [(
                "column".to_owned(),
                vec!["`count` counts the records, and takes no column.".to_owned()]
            )]
        );
        assert_eq!(
            faults(Function::Min, None, Split::Whole),
            [("column".to_owned(), vec!["`min` takes a number column.".to_owned()])]
        );
    }
}
