//! How a table counts its records (D42): exactly unless it opts in to a limit, past which the list
//! shows the limit and more, with no last page.

use super::{PaginationMode, Table};

impl<M: 'static> Table<M> {
    /// Counts at most `limit` records, for a large table that users search and filter: the count
    /// reads at most `limit + 1` keys, as `SELECT count(*) FROM (SELECT … LIMIT limit + 1)`, on every
    /// engine. Past `limit`, the pager shows "10,000+" for `count_limit(10_000)`, previous and next
    /// pages, and no last page. Below it, the count is exact.
    ///
    /// A table counts exactly by default. One that users never page to the end of can skip the
    /// count with [`simple_paginate`](Self::simple_paginate), and one that they page through deeply
    /// in key order with [`cursor_paginate`](Self::cursor_paginate).
    ///
    /// # Panics
    ///
    /// When `limit` is 0.
    #[track_caller]
    pub fn count_limit(mut self, limit: u64) -> Self {
        assert!(limit > 0, "a count limit counts at least one record");
        self.pagination.count_limit = Some(limit);
        self
    }

    /// The most records that the table counts, if it counts up to a [limit](Self::count_limit).
    pub fn counts_up_to(&self) -> Option<u64> {
        self.pagination.count_limit
    }

    /// What the table's count limit asks of it that it can't have, for `owner`'s boot check: a limit
    /// on a table that counts no records, which pages without a total.
    pub(super) fn count_problems(&self, owner: &str) -> Vec<String> {
        let Some(limit) = self.pagination.count_limit else {
            return Vec::new();
        };
        let paging = match self.pagination_mode() {
            PaginationMode::Default if self.is_paginated() => return Vec::new(),
            PaginationMode::Default | PaginationMode::Simple if !self.is_paginated() => "without_pagination()",
            PaginationMode::Default | PaginationMode::Simple => "simple_paginate()",
            PaginationMode::Cursor => "cursor_paginate()",
            PaginationMode::Infinite => "infinite_scroll()",
        };
        vec![format!(
            "{owner} counts no records, which `{paging}` pages without: remove `count_limit({limit})` or `{paging}`"
        )]
    }
}

/// The total that a page of a table that counts up to `limit` shows, after the count found
/// `counted` records, at most `limit + 1`: the count, when it is exact, and otherwise the records
/// known to exist, more than `limit`, the page's `shown` after `offset` and one more when another
/// page follows.
pub fn limited_total(limit: u64, counted: u64, offset: u64, shown: u64, has_more: bool) -> u64 {
    if counted <= limit {
        return counted;
    }
    (limit + 1).max(offset + shown + u64::from(has_more))
}

/// Where a page that starts `offset` records into `total` records sorted by their key lies from the
/// end, when it lies in their second half: the offset from the end and the number of records to
/// read in the reversed order, which reverse again into the page. Reading from the nearer end keeps
/// the last pages as fast as the first.
pub fn reversed_window(total: u64, offset: u64, per_page: u64) -> Option<(u64, u64)> {
    if offset >= total || offset < total.div_ceil(2) {
        return None;
    }
    let take = per_page.min(total - offset);
    Some((total - offset - take, take))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_table_counts_exactly_unless_it_sets_a_limit() {
        assert_eq!(Table::<Post>::new().counts_up_to(), None);
        let table = Table::<Post>::new().count_limit(10_000);
        assert_eq!(table.counts_up_to(), Some(10_000));
        assert!(table.count_problems("Subscribers").is_empty());
        let schema = serde_json::to_value(table.to_schema()).unwrap();
        assert_eq!(schema["countLimit"], json!(10_000));
        let schema = serde_json::to_value(Table::<Post>::new().to_schema()).unwrap();
        assert!(schema.get("countLimit").is_none());
    }

    #[test]
    fn a_count_limit_needs_a_table_that_counts() {
        let problems = |table: Table<Post>| table.count_limit(500).count_problems("Subscribers");
        assert_eq!(
            problems(Table::new().simple_paginate()),
            [
                "Subscribers counts no records, which `simple_paginate()` pages without: remove `count_limit(500)` or \
              `simple_paginate()`"
            ]
        );
        assert_eq!(
            problems(Table::new().cursor_paginate()),
            [
                "Subscribers counts no records, which `cursor_paginate()` pages without: remove `count_limit(500)` or \
              `cursor_paginate()`"
            ]
        );
        assert_eq!(
            problems(Table::new().without_pagination()),
            [
                "Subscribers counts no records, which `without_pagination()` pages without: remove `count_limit(500)` \
              or `without_pagination()`"
            ]
        );
        assert_eq!(problems(Table::new().infinite_scroll()).len(), 1);
    }

    #[test]
    #[should_panic(expected = "counts at least one record")]
    fn a_count_limit_counts_a_record() {
        let _ = Table::<Post>::new().count_limit(0);
    }

    #[test]
    fn a_limited_total_is_exact_below_the_limit() {
        assert_eq!(limited_total(10_000, 42, 0, 25, true), 42);
        assert_eq!(limited_total(10_000, 10_000, 0, 25, true), 10_000);
    }

    #[test]
    fn past_the_limit_the_total_counts_the_records_known_to_exist() {
        // Page 1: more than the limit.
        assert_eq!(limited_total(10_000, 10_001, 0, 25, true), 10_001);
        // Deep pages, past the limit: the page's records and one more while another page follows.
        assert_eq!(limited_total(10_000, 10_001, 20_000, 25, true), 20_026);
        assert_eq!(limited_total(10_000, 10_001, 20_000, 7, false), 20_007);
    }

    #[test]
    fn the_second_half_reads_from_the_end() {
        // 1,000,000 records, 50 a page: the first pages read forward.
        assert_eq!(reversed_window(1_000_000, 0, 50), None);
        assert_eq!(reversed_window(1_000_000, 499_950, 50), None);
        // The last page reads the last 50 from the end, and the one before it the 50 before those.
        assert_eq!(reversed_window(1_000_000, 999_950, 50), Some((0, 50)));
        assert_eq!(reversed_window(1_000_000, 999_900, 50), Some((50, 50)));
        assert_eq!(reversed_window(1_000_000, 500_000, 50), Some((499_950, 50)));
        // A last page that isn't full reads what it holds.
        assert_eq!(reversed_window(105, 100, 10), Some((0, 5)));
        assert_eq!(reversed_window(105, 90, 10), Some((5, 10)));
        // A page past the end reads nothing in reverse.
        assert_eq!(reversed_window(105, 110, 10), None);
        assert_eq!(reversed_window(0, 0, 10), None);
        assert_eq!(reversed_window(1, 0, 10), None);
        assert_eq!(reversed_window(2, 1, 10), Some((0, 1)));
    }
}
