use laravel::db::{self, Condition, Direction, Expr};
use laravel::task::try_join;
use serde_json::Value;

use super::ResourceEngine;
use super::model::ModelFacts;
use super::order::{ShownRelated, Sort, Term};
use super::pages::{by_keys, counts};
use super::query::ModelQuery;
use super::search::filtered;
use super::source::ModelSource;
use crate::macro_support::validate_filters;
use crate::resource::{BoxFuture, RecordAbility, TableQuery};
use crate::schema::props::RecordNavigation;
use crate::table::{Nulls, TableSpec};
use crate::trace::Trace;

// The most records that a page counts for its record's place, and a client's list where its pages count none, unless the
// table's `count_limit` is lower (D42).
const COUNT_LIMIT: u64 = 10_000;

// The most keys that a page reads of a list whose order SQL only sorts by, to find its record among them.
const KEY_LIMIT: u64 = 1_000;

// How many records on each side of its own a page asks the policy about, in as many reads: most policies allow the
// first, and a page gives up past the last.
const READS: [u64; 3] = [1, 9, 90];

/// The neighbours of the record whose key is `key` in the list that `query` selects of the table, as the viewer
/// sees it: the nearest before and after it that the policy allows `ability` on, and its place in the list.
pub(crate) fn record_navigation<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    key: Value,
    query: TableQuery,
    ability: RecordAbility,
) -> BoxFuture<'a, RecordNavigation> {
    Box::pin(async move {
        let trace = Trace::new(engine.slug(), "index");
        engine.authorize_view_any(trace).await?;
        let table = engine.viewer().table(engine.table()).await?;
        let query = validate_filters(&table, query, engine.viewer()).await?;
        trace
            .query(async {
                let source = engine.query()?;
                let (matching, _) = filtered(&*engine, &table, &query).await?;
                let related = ShownRelated::read(source.model(), engine.viewer()).await?;
                let list = List {
                    engine: &*engine,
                    source,
                    model: source.model(),
                    matching,
                    sort: Sort::of(source.model(), &table, &query, related)?,
                    count_limit: count_limit(&table),
                    ability,
                };
                match list.sort.terms() {
                    Some(terms) => list.around(&key, terms).await,
                    None => list.among_keys(&key).await,
                }
            })
            .await
    })
}

pub(super) fn count_limit(table: &TableSpec) -> u64 {
    table.counts_up_to().map_or(COUNT_LIMIT, |limit| limit.min(COUNT_LIMIT))
}

struct List<'l> {
    engine: &'l dyn ResourceEngine,
    source: &'l ModelSource<'l>,
    model: &'static ModelFacts,
    matching: ModelQuery,
    sort: Sort<'l>,
    count_limit: u64,
    ability: RecordAbility,
}

// Records of the list on one side of the page's own, the nearest first.
enum Side {
    // Those that a condition keeps, in the order of the terms.
    Matching(Box<Condition>, Vec<Term>),
    Keys(Vec<Value>),
}

impl List<'_> {
    // SQL compares the records with the page's own, whose values each condition reads for itself, so that the neighbours
    // of a record that left the list, as an approved comment leaves the pending ones, are still found where it was.
    async fn around(&self, key: &Value, terms: Vec<Term>) -> laravel::Result<RecordNavigation> {
        let Some(key) = self.model.decode_key(key) else {
            return Ok(RecordNavigation::default());
        };
        let is_own = self.model.key_column().eq(key);
        let own = self.sort.with_joins(self.source.scoped().filter(is_own.clone()));
        let values = self.values(&terms, &own).await?;
        let after = past(&terms, &values);
        let before = past(&terms.into_iter().map(Term::reversed).collect::<Vec<_>>(), &values);

        let mut counted = vec![self.matching.clone(), self.matching.clone().filter(is_own)];
        counted.extend(before.iter().filter_map(|side| match side {
            Side::Matching(condition, _) => Some(self.matching_past(condition)),
            Side::Keys(_) => None,
        }));
        let counts = counts(self.model, counted, Some(self.count_limit));
        let (previous, next, counts) = try_join!(self.nearest(before), self.nearest(after), counts)?;
        let within = |count: &u64| *count <= self.count_limit;
        let position = counts[2..].iter().sum::<u64>() + 1;
        Ok(RecordNavigation {
            previous,
            next,
            position: Some(position).filter(|position| counts[1] > 0 && within(position)),
            total: Some(counts[0]).filter(within),
        })
    }

    // A named sort's closure and a search's relevance order records, and tell nothing of one alone.
    async fn among_keys(&self, key: &Value) -> laravel::Result<RecordNavigation> {
        let facts = self.model.record();
        let ordered = self.sort.apply(self.matching.clone())?.limit(KEY_LIMIT + 1);
        let mut keys = self
            .model
            .get_keys(&ordered.select_column(self.model.key_column()))
            .await?;
        let within = |count: &u64| *count <= self.count_limit.min(KEY_LIMIT);
        let total = Some(keys.len() as u64).filter(within);
        let key = facts.key_text(key);
        let Some(index) = keys.iter().position(|listed| facts.key_text(listed) == key) else {
            return Ok(RecordNavigation {
                total,
                ..RecordNavigation::default()
            });
        };
        let after = keys.split_off(index + 1);
        keys.truncate(index);
        keys.reverse();
        let (previous, next) = try_join!(
            self.nearest(vec![Side::Keys(keys)]),
            self.nearest(vec![Side::Keys(after)])
        )?;
        Ok(RecordNavigation {
            previous,
            next,
            position: Some(index as u64 + 1).filter(within),
            total,
        })
    }

    // What the page's record holds of each of `terms`, or `None` for a NULL. A subquery reads the value where it is
    // compared, in the column's own type and precision.
    async fn values(&self, terms: &[Term], own: &ModelQuery) -> laravel::Result<Vec<Option<Expr>>> {
        let nullable: Vec<usize> = (0..terms.len()).filter(|&index| terms[index].is_nullable).collect();
        let mut values: Vec<Option<Expr>> = terms
            .iter()
            .map(|term| Some(db::expr(own.clone().select_column(term.target.clone()))))
            .collect();
        if nullable.is_empty() {
            return Ok(values);
        }
        let without = nullable
            .iter()
            .map(|&index| own.clone().filter(terms[index].target.clone().is_null()))
            .collect();
        let without = counts(self.model, without, Some(1)).await?;
        for (index, without) in nullable.into_iter().zip(without) {
            if without > 0 {
                values[index] = None;
            }
        }
        Ok(values)
    }

    fn matching_past(&self, condition: &Condition) -> ModelQuery {
        self.sort.with_joins(self.matching.clone()).filter(condition.clone())
    }

    // The route key of the first record of `sides` that the policy allows.
    async fn nearest(&self, sides: Vec<Side>) -> laravel::Result<Option<String>> {
        let slug = self.engine.slug();
        let mut refused = 0;
        for side in sides {
            let mut offset = 0;
            for limit in READS {
                let keys = self.keys(&side, offset, limit).await?;
                let records = by_keys(self.model, self.source.scoped(), &keys).await?;
                for record in records.iter(slug) {
                    if self.engine.allows(&record, self.ability).await?.allowed() {
                        return self.model.record().route_key_of(&record).map(Some);
                    }
                }
                refused += keys.len() as u64;
                if refused >= READS.iter().sum() {
                    return Ok(None);
                }
                if (keys.len() as u64) < limit {
                    break;
                }
                offset += limit;
            }
        }
        Ok(None)
    }

    async fn keys(&self, side: &Side, offset: u64, limit: u64) -> laravel::Result<Vec<Value>> {
        match side {
            Side::Keys(keys) => Ok(keys
                .iter()
                .skip(offset as usize)
                .take(limit as usize)
                .cloned()
                .collect()),
            Side::Matching(condition, terms) => {
                let query = terms.iter().fold(self.matching_past(condition), |query, term| {
                    term.clone().order(self.sort.driver(), query)
                });
                let page = query.offset(offset).limit(limit);
                self.model.get_keys(&page.select_column(self.model.key_column())).await
            }
        }
    }
}

// The records past the one that holds `values`, in the order of `terms`: those that share its values down to a term and
// come after it there, for each term from the last. One condition for them all would be an `or`, from which no engine
// reads a range of an index.
fn past(terms: &[Term], values: &[Option<Expr>]) -> Vec<Side> {
    let mut sides = Vec::new();
    for (index, term) in terms.iter().enumerate().rev() {
        let alike = || {
            db::all(terms[..index].iter().zip(values).map(|(term, value)| match value {
                Some(value) => term.target.clone().eq(value.clone()),
                None => term.target.clone().is_null(),
            }))
        };
        let target = term.target.clone();
        // A NULL is left out of these, and an order that names its place reads no index.
        let mut from_term = terms[index..].to_vec();
        from_term[0].is_nullable = false;
        match (&values[index], term.nulls) {
            (Some(value), nulls) => {
                let past = match term.direction {
                    Direction::Asc => target.clone().gt(value.clone()),
                    Direction::Desc => target.clone().lt(value.clone()),
                };
                sides.push(Side::Matching(Box::new(alike() & past), from_term));
                if term.is_nullable && nulls == Nulls::Last {
                    let at_null = Box::new(alike() & target.is_null());
                    sides.push(Side::Matching(at_null, terms[index + 1..].to_vec()));
                }
            }
            (None, Nulls::First) => sides.push(Side::Matching(Box::new(alike() & target.is_not_null()), from_term)),
            (None, Nulls::Last) => {}
        }
    }
    sides
}
