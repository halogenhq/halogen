use laravel::db::{self, AssertSqlSafe, Builder, Connection, col, raw};
use laravel::pagination::Paginator;

use super::model::ModelFacts;
use super::order::Sort;
use super::query::ModelQuery;
use super::records::Records;
use crate::table::{limited_total, reversed_window};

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
    // The page of the `matching` records in `sort`'s order.
    //
    // The first page reads its records while the count runs. A page past the last shows the last page, and a page in the
    // second half of a keyset order reads its records from the end, in the reversed order, so that the last pages are as
    // fast as the first.
    //
    // A page that carries the total doesn't count again, unless it doesn't hold the records that the total promises, or
    // lies in the second half, where a total that changed would shift the records read from the end.
    pub(crate) async fn read(
        self,
        model: &ModelFacts,
        matching: &ModelQuery,
        sort: &Sort<'_>,
    ) -> laravel::Result<(Records, Paginator<()>)> {
        let page = self.page.unwrap_or(1).max(1);
        if let Some(limit) = self.count_limit {
            return self.read_counting_up_to(limit, page, model, matching, sort).await;
        }
        let per_page = self.per_page;
        let total = match self.total {
            Some(total) if !reads_from_end(sort.is_keyset(), total, page, per_page) => total,
            _ if page == 1 => {
                let first = sort.apply(matching.clone())?.limit(per_page).get();
                let (total, records) = laravel::task::try_join!(matching.count(), first)?;
                return Ok(numbered(records, total, per_page, 1));
            }
            _ => matching.count().await?,
        };
        let (records, read) = window(model, matching, sort, total, page, per_page).await?;
        if holds_its_records(total, read.current_page(), per_page, records.len() as u64) {
            return Ok((records, read));
        }
        // The records changed since the list counted them.
        window(model, matching, sort, matching.count().await?, page, per_page).await
    }

    async fn read_counting_up_to(
        self,
        limit: u64,
        page: u64,
        model: &ModelFacts,
        matching: &ModelQuery,
        sort: &Sort<'_>,
    ) -> laravel::Result<(Records, Paginator<()>)> {
        let per_page = self.per_page;
        let connection = model.connection()?;
        let counted = connection.table(matching.clone().limit(limit + 1).into_source("counted"));
        let ordered = sort.apply(matching.clone())?;
        // Past the limit, one more record than the page tells whether another page follows.
        let offset = (page - 1) * per_page;
        let read = ordered.clone().offset(offset).limit(per_page + 1).get();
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
                let records = ordered.offset((last - 1) * per_page).limit(per_page).get().await?;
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
    model: &ModelFacts,
    matching: &ModelQuery,
    sort: &Sort<'_>,
    total: u64,
    page: u64,
    per_page: u64,
) -> laravel::Result<(Records, Paginator<()>)> {
    let page = page.min(last_page_of(total, per_page));
    let offset = (page - 1) * per_page;
    let from_end = sort
        .is_keyset()
        .then(|| reversed_window(total, offset, per_page))
        .flatten();
    let records = match from_end {
        Some((from_end, take)) => {
            let reversed = sort.reversed().apply(matching.clone())?;
            let mut records = reversed.offset(from_end).limit(take).get().await?;
            records.reverse();
            records
        }
        None if total == 0 => model.no_records(),
        None => {
            let ordered = sort.apply(matching.clone())?;
            ordered.offset(offset).limit(per_page).get().await?
        }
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
