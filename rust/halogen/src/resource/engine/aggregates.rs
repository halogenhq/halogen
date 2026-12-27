use std::any::TypeId;

use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde_json::Value;

use super::ResourceEngine;
use super::columns::ColumnKind;
use super::model::ModelFacts;
use super::query::ModelQuery;
use super::search::filtered;
use crate::macro_support::validate_filters;
use crate::offered::unread_column;
use crate::resource::{BoxFuture, TableQuery};
use crate::schema::{Interval, StatComparison, StatRange};
use crate::table::TableSpec;
use crate::trace::Trace;
use crate::widgets::{
    Aggregate, Function, GroupRow, Groups, Moment, OTHER, PartitionValue, TrendValue, arranged, compared, last_buckets,
    zero_for_no_sum,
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
    /// A group per value of `by`: a column whose type has options or is a `bool`, or a relation to
    /// one record whose column the table shows, by its foreign key.
    Values {
        /// The column, or the relation.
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
    /// The rows of each related record's key, `null` for those that relate none, in no order, which
    /// the related records that the viewer may see name.
    Related {
        /// The related model.
        related: TypeId,
        /// The rows of each key.
        groups: Vec<GroupRow<Value>>,
    },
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
        let Some(source) = engine.source().query() else {
            return Err(InvalidInput::new()
                .with("aggregate", "These records can't be aggregated.")
                .into());
        };
        let named = Named::of(source.model(), &table, &aggregation)?;
        let query = validate_filters(&table, query, engine.viewer()).await?;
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
    Related {
        foreign_key: &'static str,
        related: TypeId,
        key: super::columns::Decoded,
    },
}

impl Named {
    fn of(model: &ModelFacts, table: &TableSpec, aggregation: &Aggregation) -> laravel::Result<Self> {
        let mut invalid = InvalidInput::new();
        let seen: Vec<(&'static str, ColumnKind)> = table
            .iter_columns()
            .filter_map(|column| model.aggregated_column(column.name()))
            .collect();
        let column = |field: &str, name: &str, invalid: &mut InvalidInput| {
            let found = seen.iter().copied().find(|(seen, _)| *seen == name);
            if found.is_none() {
                let names: Vec<&str> = seen.iter().map(|(name, _)| *name).collect();
                invalid.add(field, unread_column(name, &names));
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
            Split::Values { by } => match related(model, table, by) {
                Some(split) => Some(split),
                None => match column("by", by, &mut invalid) {
                    Some((by, ColumnKind::Grouped(groups, key))) => Some(NamedSplit::Values { by, groups, key }),
                    Some(_) => {
                        invalid.add(
                            "by",
                            format!("`{by}` has neither options nor `true` and `false`, and relates no record."),
                        );
                        None
                    }
                    None => None,
                },
            },
        };
        match (aggregate, split) {
            (Some(aggregate), Some(split)) if invalid.is_empty() => Ok(Self { aggregate, split }),
            _ => Err(invalid.into()),
        }
    }
}

// The relation `by` to one record, named by itself or by its foreign key as a list's relationship column is, when the
// table shows the key or a column of the related record.
fn related(model: &ModelFacts, table: &TableSpec, by: &str) -> Option<NamedSplit> {
    let by = model
        .foreign_keys()
        .into_iter()
        .find_map(|(relation, key)| (key == by).then_some(relation))
        .unwrap_or(by);
    let (relation, foreign_key) = (model.relation(by)?, model.foreign_key(by)?);
    let is_shown = table.iter_columns().any(|column| {
        let name = column.name();
        name == foreign_key.name || name.strip_prefix(by).is_some_and(|rest| rest.starts_with('.'))
    });
    is_shown.then(|| NamedSplit::Related {
        foreign_key: foreign_key.name,
        related: relation.related.into(),
        key: relation.row_key(),
    })
}

async fn run(engine: &dyn ResourceEngine, matching: ModelQuery, named: Named) -> laravel::Result<Aggregated> {
    let (model, aggregate) = (engine.query()?.model(), named.aggregate);
    Ok(match named.split {
        NamedSplit::Whole => Aggregated::Figure {
            value: zero_for_no_sum(aggregate, model.aggregate(matching, aggregate, None).await?),
            comparison: None,
        },
        NamedSplit::Recent { date, days } => {
            let (value, comparison) = compared(
                aggregate,
                date,
                Moment::of::<Timestamp>,
                StatRange::days(days),
                |within| model.aggregate(matching.clone(), aggregate, Some(within)),
            )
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
        NamedSplit::Related {
            foreign_key,
            related,
            key,
        } => Aggregated::Related {
            related,
            groups: model.group(matching, aggregate, foreign_key, key).await?,
        },
    })
}

#[cfg(test)]
mod tests {
    use laravel::validation::InvalidInput;

    use super::super::columns::{
        ColumnFact, ColumnType, DateColumn as _, GroupedColumn as _, NumberColumn as _, OtherColumn as _, Searched,
    };
    use super::super::conditions::untyped;
    use super::super::fixtures::{Article, Author};
    use super::super::relations::RelationFact;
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
        let unknown = |name: &str| {
            vec![format!(
                "These records have no column `{name}` that you may read. The columns are `votes`, `title`, `is_featured`, \
                 `deleted_at`."
            )]
        };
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
                vec!["`votes` has neither options nor `true` and `false`, and relates no record.".to_owned()]
            )]
        );
    }

    #[test]
    fn by_names_a_relation_whose_key_or_related_column_the_table_shows() {
        let model = ModelFacts::of(Article::query)
            .columns(vec![fact!(votes), fact!(author_id)])
            .relations(vec![RelationFact::new("author", Article::author, Some(Author::query))]);
        let aggregation = Aggregation {
            function: Function::Count,
            column: None,
            split: by("author"),
        };
        let shown = TableSpec::from(Table::<Article>::new().columns((TextColumn::new(Article::author_id),)));
        assert!(Named::of(&model, &shown, &aggregation).is_ok());
        let hidden = TableSpec::from(Table::<Article>::new().columns((TextColumn::new(Article::votes),)));
        let error = Named::of(&model, &hidden, &aggregation)
            .err()
            .expect("a relation that the table hides");
        let invalid = error.downcast_ref::<InvalidInput>().expect("an invalid input");
        assert_eq!(
            invalid.errors()["by"],
            ["These records have no column `author` that you may read. The columns are `votes`."]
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
