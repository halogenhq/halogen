//! The pages of a resource's list, in the order that its table sorts by: numbered, with an exact
//! count or one up to a limit (D42), simple, or by cursor.

use laravel::db::{self, Builder};
use laravel::model::Model;
use laravel::pagination::{CursorPaginator, Paginator, SimplePaginator};

use crate::model_database::connection;
use crate::table::{limited_total, reversed_window};

/// The order of a list's records, which its pages read them in.
pub trait ListOrder<M>: Sized {
    /// `builder`'s records in this order.
    fn apply(&self, builder: Builder<M>) -> Builder<M>;

    /// Whether the order is by columns alone, which a keyset can page after a record by.
    fn is_keyset(&self) -> bool;

    /// The order reversed, which reads the last records of a keyset order first.
    fn reversed(&self) -> Self;
}

/// Page `page` of the `matching` records in `order`, the table's own page, or the first without
/// one: never the request's `page`, which another table on the page may own.
///
/// The count is exact, or with a `count_limit`, reads at most `limit + 1` records (D42). The first
/// page reads its records while the count runs. A page past the last shows the last page, and a page
/// in the second half of a keyset order reads its records from the end, in the reversed order, so
/// that the last pages are as fast as the first.
///
/// A visit to another page that carries the `total` that the list counted doesn't count again,
/// unless the page doesn't hold the records that the total promises, or lies in the second half,
/// where a total that changed would shift the records read from the end.
///
/// # Errors
///
/// Fails when a query fails.
pub async fn numbered_page<M: Model, O: ListOrder<M>>(
    matching: &Builder<M>,
    order: &O,
    per_page: u64,
    page: Option<u64>,
    total: Option<u64>,
    count_limit: Option<u64>,
) -> laravel::Result<Paginator<M>> {
    let page = page.unwrap_or(1).max(1);
    let ordered = || order.apply(matching.clone());
    let count = || async {
        match count_limit {
            Some(limit) => {
                let first = matching.clone().limit(limit + 1);
                connection::<M>()?.table(db::sub(first, "counted")).count().await
            }
            None => matching.clone().count().await,
        }
    };
    if let Some(limit) = count_limit {
        // Past the limit, one more record than the page tells whether another page follows.
        let offset = (page - 1) * per_page;
        let read = ordered().offset(offset).limit(per_page + 1).get();
        let (counted, mut items) = match total {
            Some(total) if page > 1 => (total.min(limit + 1), read.await?),
            _ => laravel::task::try_join!(count(), read)?,
        };
        let has_more = items.len() as u64 > per_page;
        items.truncate(per_page as usize);
        if items.is_empty() && page > 1 {
            let counted = count().await?;
            if counted <= limit {
                return last_page(ordered(), counted, per_page).await;
            }
        }
        let total = limited_total(limit, counted, offset, items.len() as u64, has_more);
        return Ok(Paginator::new(items, total, per_page, page));
    }
    let (total, first) = match total {
        Some(total) if !reads_from_end(order.is_keyset(), total, page, per_page) => (total, None),
        _ if page == 1 => {
            let (total, items) = laravel::task::try_join!(count(), ordered().limit(per_page).get())?;
            (total, Some(items))
        }
        _ => (count().await?, None),
    };
    if let Some(items) = first {
        return Ok(Paginator::new(items, total, per_page, 1));
    }
    let paged = window(matching, order, total, page, per_page).await?;
    if holds_its_records(total, paged.current_page(), per_page, paged.items().len() as u64) {
        return Ok(paged);
    }
    // The records changed since the list counted them.
    window(matching, order, count().await?, page, per_page).await
}

/// Page `page` of the records without a count, the table's own as in [`numbered_page`].
///
/// # Errors
///
/// Fails when the query fails.
pub async fn simple_page<M: Model>(
    builder: &Builder<M>,
    per_page: u64,
    page: Option<u64>,
) -> laravel::Result<SimplePaginator<M>> {
    builder.simple_paginate(per_page).page(page.unwrap_or(1)).await
}

/// The page after or before `cursor`, the table's own, or the first page without one: never the
/// request's `cursor`, which another table on the page may own.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn cursor_page<M: Model>(
    builder: Builder<M>,
    per_page: u64,
    cursor: Option<String>,
) -> laravel::Result<CursorPaginator<M>> {
    // Text that isn't a cursor reads as the first page.
    builder
        .cursor_paginate(per_page)
        .cursor(cursor.unwrap_or_default())
        .await
}

/// Page `page` of `total` records, or the last page when it lies past it, read from the end of a
/// keyset order when it lies in its second half.
async fn window<M: Model, O: ListOrder<M>>(
    matching: &Builder<M>,
    order: &O,
    total: u64,
    page: u64,
    per_page: u64,
) -> laravel::Result<Paginator<M>> {
    let page = page.min(last_page_of(total, per_page));
    let offset = (page - 1) * per_page;
    let reversed = order
        .is_keyset()
        .then(|| reversed_window(total, offset, per_page))
        .flatten();
    let items = match reversed {
        Some((from_end, take)) => {
            let mut items = order
                .reversed()
                .apply(matching.clone())
                .offset(from_end)
                .limit(take)
                .get()
                .await?;
            items.reverse();
            items
        }
        None if total == 0 => Vec::new(),
        None => {
            order
                .apply(matching.clone())
                .offset(offset)
                .limit(per_page)
                .get()
                .await?
        }
    };
    Ok(Paginator::new(items, total, per_page, page))
}

/// The last page of `counted` records of `ordered`, for a table that counts up to a limit whose
/// page lies past them.
async fn last_page<M: Model>(ordered: Builder<M>, counted: u64, per_page: u64) -> laravel::Result<Paginator<M>> {
    let last = last_page_of(counted, per_page);
    let items = ordered.offset((last - 1) * per_page).limit(per_page).get().await?;
    Ok(Paginator::new(items, counted, per_page, last))
}

/// The number of the last page of `total` records, the first when there are none.
fn last_page_of(total: u64, per_page: u64) -> u64 {
    total.div_ceil(per_page).max(1)
}

/// Whether page `page` of `total` records, in a keyset order or not, reads from the end: when it
/// lies in the second half of a keyset order, past the last page reading as the last.
fn reads_from_end(is_keyset: bool, total: u64, page: u64, per_page: u64) -> bool {
    let page = page.min(last_page_of(total, per_page));
    is_keyset && reversed_window(total, (page - 1) * per_page, per_page).is_some()
}

/// Whether page `page`, which read `read` records, holds the records that `total` promises it: none
/// but on an empty list's only page.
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
