use std::collections::HashMap;

use laravel::db::{self, AssertSqlSafe, Builder, Condition, Connection, Expr, col, raw};
use laravel::pagination::{CursorPaginator, Paginator, SimplePaginator};
use serde_json::Value;

use super::model::ModelFacts;
use super::order::Sort;
use super::query::ModelQuery;
use super::records::Records;
use crate::table::{limited_total, reversed_window};

// The records of a list and the order that its pages read them in.
pub(crate) struct Listing<'l> {
    pub(crate) model: &'l ModelFacts,
    // Those that the list's search, filters and tab keep.
    pub(crate) matching: ModelQuery,
    // Every record that the viewer may reach. Both queries load what a page shows of its records.
    pub(crate) reachable: ModelQuery,
    pub(crate) sort: Sort<'l>,
}

impl Listing<'_> {
    pub(crate) async fn simple_page(
        &self,
        per_page: u64,
        page: Option<u64>,
    ) -> laravel::Result<(Records, SimplePaginator<()>)> {
        let ordered = self.sort.apply(self.matching.clone())?;
        if !self.sort.joins() {
            return ordered.simple_page(per_page, page).await;
        }
        let (keys, page) = self.model.simple_key_page(&self.keys(ordered), per_page, page).await?;
        Ok((self.of_keys(&keys).await?, page))
    }

    pub(crate) async fn cursor_page(
        &self,
        per_page: u64,
        cursor: Option<String>,
    ) -> laravel::Result<(Records, CursorPaginator<()>)> {
        if !self.sort.joins() {
            let ordered = self.sort.apply(self.matching.clone())?;
            return ordered.cursor_page(per_page, cursor).await;
        }
        let keys = self.sort.cursor_keys(self.matching.clone());
        let (keys, page) = self.model.cursor_key_page(&keys, per_page, cursor).await?;
        Ok((self.of_keys(&keys).await?, page))
    }

    // The first `limit` records, of those that `condition` keeps when it is given.
    pub(super) async fn first(&self, condition: Option<Condition>, limit: u64) -> laravel::Result<Records> {
        let matching = self.matching.clone().filter_some(condition);
        self.window(matching, &self.sort, 0, limit).await
    }

    // `limit` records after the first `offset` in `sort`, the list's order or its reverse. An order that joins a table
    // sorts the keys alone, and their records are read after it: MySQL and MariaDB write the rows of such a join to a
    // temporary table before they sort them, with every column that the query selects.
    async fn read(&self, sort: &Sort<'_>, offset: u64, limit: u64) -> laravel::Result<Records> {
        self.window(self.matching.clone(), sort, offset, limit).await
    }

    async fn window(&self, matching: ModelQuery, sort: &Sort<'_>, offset: u64, limit: u64) -> laravel::Result<Records> {
        let ordered = sort.apply(matching)?.offset(offset).limit(limit);
        if !sort.joins() {
            return ordered.get().await;
        }
        self.of_keys(&self.model.get_keys(&self.keys(ordered)).await?).await
    }

    fn keys(&self, ordered: ModelQuery) -> Builder {
        ordered.select_column(self.model.key_column())
    }

    async fn of_keys(&self, keys: &[Value]) -> laravel::Result<Records> {
        by_keys(self.model, self.reachable.clone(), keys).await
    }
}

// The records of `keys` that `query` finds, in the order of `keys`.
pub(super) async fn by_keys(model: &ModelFacts, query: ModelQuery, keys: &[Value]) -> laravel::Result<Records> {
    let wanted: Vec<Expr> = keys.iter().filter_map(|key| model.decode_key(key)).collect();
    if wanted.is_empty() {
        return Ok(model.record().no_records());
    }
    let found = query.filter(model.key_column().is_in(wanted)).get().await?;
    let mut indexes = HashMap::with_capacity(found.len());
    for (index, record) in found.iter("").enumerate() {
        indexes.insert(model.record().key_text(&model.record().key_of(&record)?), index);
    }
    let order: Vec<usize> = keys
        .iter()
        .filter_map(|key| indexes.remove(&model.record().key_text(key)))
        .collect();
    Ok(found.arranged(&order))
}

// The numbered page that a list asks for.
pub(crate) struct NumberedPage {
    // The table's own, or the first without one: never the request's `page`, which another table on the page may own.
    pub(crate) page: Option<u64>,
    pub(crate) per_page: u64,
    // The total that the list counted before, which a visit to another of its pages carries.
    pub(crate) total: Option<u64>,
    // The most records that the table counts (D42), which the count reads one past.
    pub(crate) count_limit: Option<u64>,
}

impl NumberedPage {
    // The page of `listing`'s records.
    //
    // The first page reads its records while the count runs. A page past the last shows the last page, and a page in the
    // second half of a keyset order reads its records from the end, in the reversed order, so that the last pages are as
    // fast as the first.
    //
    // A page that carries the total doesn't count again, unless it doesn't hold the records that the total promises, or
    // lies in the second half, where a total that changed would shift the records read from the end.
    pub(crate) async fn read(self, listing: &Listing<'_>) -> laravel::Result<(Records, Paginator<()>)> {
        let page = self.page.unwrap_or(1).max(1);
        if let Some(limit) = self.count_limit {
            return self.read_counting_up_to(limit, page, listing).await;
        }
        let (per_page, matching) = (self.per_page, &listing.matching);
        let total = match self.total {
            Some(total) if !reads_from_end(listing.sort.is_keyset(), total, page, per_page) => total,
            _ if page == 1 => {
                let first = listing.read(&listing.sort, 0, per_page);
                let (total, records) = laravel::task::try_join!(matching.count(), first)?;
                return Ok(numbered(records, total, per_page, 1));
            }
            _ => matching.count().await?,
        };
        let (records, read) = window(listing, total, page, per_page).await?;
        if holds_its_records(total, read.current_page(), per_page, records.len() as u64) {
            return Ok((records, read));
        }
        // The records changed since the list counted them.
        window(listing, matching.count().await?, page, per_page).await
    }

    async fn read_counting_up_to(
        self,
        limit: u64,
        page: u64,
        listing: &Listing<'_>,
    ) -> laravel::Result<(Records, Paginator<()>)> {
        let (per_page, sort) = (self.per_page, &listing.sort);
        let connection = listing.model.connection()?;
        let counted = connection.table(listing.matching.clone().limit(limit + 1).into_source("counted"));
        // Past the limit, one more record than the page tells whether another page follows.
        let offset = (page - 1) * per_page;
        let read = listing.read(sort, offset, per_page + 1);
        let (count, mut records) = match self.total {
            Some(total) if page > 1 => (total.min(limit + 1), read.await?),
            _ => laravel::task::try_join!(counted.count(), read)?,
        };
        let has_more = records.len() as u64 > per_page;
        records.truncate(per_page as usize);
        if records.is_empty() && page > 1 {
            let count = counted.count().await?;
            if count <= limit {
                let last = last_page_of(count, per_page);
                let records = listing.read(sort, (last - 1) * per_page, per_page).await?;
                return Ok(numbered(records, count, per_page, last));
            }
        }
        let total = limited_total(limit, count, offset, records.len() as u64, has_more);
        Ok(numbered(records, total, per_page, page))
    }
}

fn numbered(records: Records, total: u64, per_page: u64, page: u64) -> (Records, Paginator<()>) {
    let items = vec![(); records.len()];
    (records, Paginator::new(items, total, per_page, page))
}

async fn window(
    listing: &Listing<'_>,
    total: u64,
    page: u64,
    per_page: u64,
) -> laravel::Result<(Records, Paginator<()>)> {
    let sort = &listing.sort;
    let page = page.min(last_page_of(total, per_page));
    let offset = (page - 1) * per_page;
    let from_end = sort
        .is_keyset()
        .then(|| reversed_window(total, offset, per_page))
        .flatten();
    let records = match from_end {
        Some((from_end, take)) => {
            let mut records = listing.read(&sort.reversed(), from_end, take).await?;
            records.reverse();
            records
        }
        None if total == 0 => listing.model.record().no_records(),
        None => listing.read(sort, offset, per_page).await?,
    };
    Ok(numbered(records, total, per_page, page))
}

// How many records each of `matching` holds, in its order: up to one past `count_limit`, which tells that more match.
// One statement counts them all, a branch of a union for each, so that each reads the index of its own conditions.
pub(crate) async fn counts(
    model: &ModelFacts,
    matching: Vec<ModelQuery>,
    count_limit: Option<u64>,
) -> laravel::Result<Vec<u64>> {
    let keys = matching
        .into_iter()
        .map(|matching| match count_limit {
            Some(limit) => matching.limit(limit + 1),
            None => matching,
        })
        .map(|matching| matching.unordered().select_column(model.key_column()))
        .collect();
    count_each(&model.connection()?, keys).await
}

async fn count_each(connection: &Connection, queries: Vec<Builder>) -> laravel::Result<Vec<u64>> {
    let mut counts = vec![0; queries.len()];
    let counted = queries.into_iter().enumerate().map(|(index, query)| {
        // A union's rows come in no order of their own, so each carries its branch.
        let branch = raw!(AssertSqlSafe(index.to_string()));
        connection
            .table(db::sub(query, "counted"))
            .select((branch.alias("branch"), col("*").count().alias("total")))
    });
    for (branch, total) in db::union_all(counted).get::<(usize, u64)>().await? {
        counts[branch] = total;
    }
    Ok(counts)
}

fn last_page_of(total: u64, per_page: u64) -> u64 {
    total.div_ceil(per_page).max(1)
}

fn reads_from_end(is_keyset: bool, total: u64, page: u64, per_page: u64) -> bool {
    let page = page.min(last_page_of(total, per_page));
    is_keyset && reversed_window(total, (page - 1) * per_page, per_page).is_some()
}

fn holds_its_records(total: u64, page: u64, per_page: u64, read: u64) -> bool {
    let expected = total.saturating_sub((page - 1) * per_page).min(per_page);
    read == expected && (expected > 0 || total == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_list_has_one_page() {
        assert_eq!(last_page_of(0, 10), 1);
        assert_eq!(last_page_of(10, 10), 1);
        assert_eq!(last_page_of(11, 10), 2);
    }

    #[test]
    fn a_keyset_order_reads_its_second_half_from_the_end() {
        assert!(!reads_from_end(true, 100, 5, 10));
        assert!(reads_from_end(true, 100, 6, 10));
        assert!(!reads_from_end(false, 100, 6, 10));
    }

    #[test]
    fn a_page_past_the_last_reads_as_the_last() {
        assert!(reads_from_end(true, 100, 50, 10));
        assert!(!reads_from_end(true, 1, 50, 10));
    }

    #[test]
    fn a_page_holds_its_records_unless_the_list_changed() {
        assert!(holds_its_records(25, 3, 10, 5));
        assert!(!holds_its_records(25, 3, 10, 4));
        assert!(holds_its_records(0, 1, 10, 0));
        assert!(!holds_its_records(25, 4, 10, 0));
    }
}
