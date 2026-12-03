//! How a table pages through its records, by page number, with or without a total, or by cursor,
//! and how many of them a selection may hold.

use super::Table;

/// The page sizes that the per-page selector offers unless [`Table::paginated`] sets others. The
/// first one is the default.
pub const PER_PAGE_OPTIONS: [u64; 4] = [10, 25, 50, 100];

/// The most records a page holds: no page size may be larger.
pub const MAX_PER_PAGE: u64 = 100;

/// The most records that a bulk action runs on unless [`Table::max_selectable_records`] sets
/// another limit (D12).
pub const MAX_SELECTABLE_RECORDS: u64 = 1000;

/// How a table moves between pages, as Filament's `PaginationMode` names it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PaginationMode {
    /// Numbered pages with a total, read from `page`.
    #[default]
    Default,
    /// Previous and next pages, read from `page`, without counting the records.
    Simple,
    /// Previous and next pages after an opaque `cursor`, without counting the records.
    Cursor,
}

/// A table's pagination and selection settings.
#[derive(Debug, Clone)]
pub(super) struct Pagination {
    mode: PaginationMode,
    options: Vec<u64>,
    default_option: Option<u64>,
    pub(super) max_selectable_records: u64,
    pub(super) select_current_page_only: bool,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            mode: PaginationMode::Default,
            options: PER_PAGE_OPTIONS.to_vec(),
            default_option: None,
            max_selectable_records: MAX_SELECTABLE_RECORDS,
            select_current_page_only: false,
        }
    }
}

impl<M: 'static> Table<M> {
    /// Pages with previous and next only, without counting the records, so that the pages of a
    /// large table stay fast. A page fetches one record more than it shows, to tell whether
    /// another page follows.
    pub fn simple_paginate(mut self) -> Self {
        self.pagination.mode = PaginationMode::Simple;
        self
    }

    /// Pages with previous and next only, after a cursor rather than an offset, so that deep pages
    /// stay fast and the table never counts its records.
    ///
    /// A cursor holds the sorted column's value, which can't be NULL: in a cursor-paginated table,
    /// only make columns that never hold NULL sortable.
    pub fn cursor_paginate(mut self) -> Self {
        self.pagination.mode = PaginationMode::Cursor;
        self
    }

    /// How the table pages its records.
    pub fn pagination_mode(&self) -> PaginationMode {
        self.pagination.mode
    }

    /// Sets the page sizes that the per-page selector offers, which are the only ones a request may
    /// ask for: a `per_page` that isn't one of them gets the
    /// [default](Self::default_pagination_page_option).
    ///
    /// # Panics
    ///
    /// When `options` is empty, or holds a size of 0 or larger than [`MAX_PER_PAGE`].
    #[track_caller]
    pub fn paginated(mut self, options: impl IntoIterator<Item = u64>) -> Self {
        let mut sizes = Vec::new();
        for size in options {
            assert!(
                (1..=MAX_PER_PAGE).contains(&size),
                "a page size must be between 1 and {MAX_PER_PAGE}, not {size}"
            );
            if !sizes.contains(&size) {
                sizes.push(size);
            }
        }
        assert!(!sizes.is_empty(), "`paginated` needs at least one page size");
        self.pagination.options = sizes;
        self
    }

    /// Sets the page size of a request that asks for none, or for one that the table doesn't offer.
    /// It must be one of the [`paginated`](Self::paginated) sizes; otherwise the first of them is
    /// the default.
    pub fn default_pagination_page_option(mut self, size: u64) -> Self {
        self.pagination.default_option = Some(size);
        self
    }

    /// The page sizes that the per-page selector offers.
    pub fn pagination_page_options(&self) -> &[u64] {
        &self.pagination.options
    }

    /// The page size of a request that asks for none, or for one that the table doesn't offer.
    pub fn default_per_page(&self) -> u64 {
        let options = &self.pagination.options;
        self.pagination
            .default_option
            .filter(|size| options.contains(size))
            .unwrap_or(options[0])
    }

    /// The page size for a request's `per_page`: the size it asks for when the table offers it,
    /// and the [default](Self::default_per_page) otherwise.
    pub fn per_page(&self, requested: Option<u64>) -> u64 {
        requested
            .filter(|size| self.pagination.options.contains(size))
            .unwrap_or_else(|| self.default_per_page())
    }

    /// Sets the most records that a bulk action runs on, [`MAX_SELECTABLE_RECORDS`] unless set. The
    /// list offers to select every matching record only when they are no more.
    pub fn max_selectable_records(mut self, count: u64) -> Self {
        self.pagination.max_selectable_records = count;
        self
    }

    /// Leaves out the offer to select every matching record, so that a selection holds the rows of
    /// the pages the user selected. A bulk action still runs on at most
    /// [`max_selectable_records`](Self::max_selectable_records).
    pub fn select_current_page_only(mut self) -> Self {
        self.pagination.select_current_page_only = true;
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn tables_page_by_number_unless_simple_or_cursor_paginated() {
        assert_eq!(Table::<Post>::new().pagination_mode(), PaginationMode::Default);
        assert_eq!(
            Table::<Post>::new().simple_paginate().pagination_mode(),
            PaginationMode::Simple
        );
        assert_eq!(
            Table::<Post>::new().cursor_paginate().pagination_mode(),
            PaginationMode::Cursor
        );
    }

    #[test]
    fn a_page_size_the_table_doesnt_offer_gets_the_default() {
        let table = Table::<Post>::new();
        assert_eq!(table.pagination_page_options(), PER_PAGE_OPTIONS);
        assert_eq!(table.per_page(None), 10);
        assert_eq!(table.per_page(Some(25)), 25);
        assert_eq!(table.per_page(Some(100)), 100);
        for unlisted in [7, 0, 500] {
            assert_eq!(table.per_page(Some(unlisted)), 10, "{unlisted}");
        }

        let table = Table::<Post>::new()
            .paginated([10, 25, 50, 25])
            .default_pagination_page_option(25);
        assert_eq!(table.pagination_page_options(), [10, 25, 50]);
        assert_eq!(table.per_page(None), 25);
        assert_eq!(table.per_page(Some(100)), 25);
        assert_eq!(table.per_page(Some(50)), 50);

        let unlisted_default = Table::<Post>::new()
            .paginated([5, 15])
            .default_pagination_page_option(25);
        assert_eq!(unlisted_default.per_page(None), 5);
    }

    #[test]
    #[should_panic(expected = "between 1 and 100, not 500")]
    fn a_page_size_is_capped() {
        let _ = Table::<Post>::new().paginated([10, 500]);
    }

    #[test]
    #[should_panic(expected = "at least one page size")]
    fn a_table_offers_a_page_size() {
        let _ = Table::<Post>::new().paginated([]);
    }

    #[test]
    fn the_schema_carries_the_page_sizes_and_the_selection_limits() {
        let schema = serde_json::to_value(Table::<Post>::new().to_schema()).unwrap();
        assert_eq!(schema["paginationPageOptions"], json!([10, 25, 50, 100]));
        assert_eq!(schema["defaultPaginationPageOption"], json!(10));
        assert_eq!(schema["maxSelectableRecords"], json!(MAX_SELECTABLE_RECORDS));
        assert!(schema.get("selectCurrentPageOnly").is_none());

        let table = Table::<Post>::new()
            .paginated([10, 25, 50])
            .default_pagination_page_option(25)
            .max_selectable_records(50)
            .select_current_page_only();
        let schema = serde_json::to_value(table.to_schema()).unwrap();
        assert_eq!(schema["paginationPageOptions"], json!([10, 25, 50]));
        assert_eq!(schema["defaultPaginationPageOption"], json!(25));
        assert_eq!(schema["maxSelectableRecords"], json!(50));
        assert_eq!(schema["selectCurrentPageOnly"], json!(true));
    }
}
