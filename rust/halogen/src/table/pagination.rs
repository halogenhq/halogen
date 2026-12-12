//! How a table pages through its records, by page number, with or without a total, by cursor, as
//! the list scrolls, or on one page, and how many of them a selection may hold.

use super::{SortTarget, Table};
use crate::schema;

/// The page sizes that the per-page selector offers unless [`Table::paginated`] sets others. The
/// first one is the default.
pub const PER_PAGE_OPTIONS: [u64; 4] = [10, 25, 50, 100];

/// The most records that a bulk action runs on unless [`Table::max_selectable_records`] sets
/// another limit (D12). It is also the largest page: a page that the user selects whole never holds
/// more than a selection may.
pub const MAX_SELECTABLE_RECORDS: u64 = 1000;

/// The most records that a [client-side](Table::client_side) table sends the browser at once, its
/// row cap: the table's `max_selectable_records` may not be larger.
pub const MAX_CLIENT_SIDE_RECORDS: u64 = 1000;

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
    /// Pages after an opaque `cursor`, which the list loads one after another as its end scrolls
    /// into view, without counting the records.
    Infinite,
}

impl PaginationMode {
    /// Whether the table pages after a cursor, which holds the sorted columns' values.
    pub fn is_cursor(self) -> bool {
        matches!(self, Self::Cursor | Self::Infinite)
    }
}

/// A table's pagination and selection settings.
#[derive(Debug, Clone)]
pub(super) struct Pagination {
    mode: PaginationMode,
    options: Vec<u64>,
    default_option: Option<u64>,
    all_option: bool,
    paginated: bool,
    extreme_links: bool,
    client_side: bool,
    pub(super) count_limit: Option<u64>,
    pub(super) max_selectable_records: u64,
    pub(super) select_current_page_only: bool,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            mode: PaginationMode::Default,
            options: PER_PAGE_OPTIONS.to_vec(),
            default_option: None,
            all_option: false,
            paginated: true,
            extreme_links: false,
            client_side: false,
            count_limit: None,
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
    /// A cursor holds the sorted columns' values, which can't be NULL: in a cursor-paginated table,
    /// only make columns that never hold NULL sortable, and group only by such a column, in its
    /// own order.
    pub fn cursor_paginate(mut self) -> Self {
        self.pagination.mode = PaginationMode::Cursor;
        self
    }

    /// Pages by cursor, as [`cursor_paginate`](Self::cursor_paginate) does, and loads the next page
    /// as the list's end scrolls into view, so that a queue read on a phone scrolls on without a
    /// pager. The records of each page join those above them, and a change of the search, a filter,
    /// the sort or the tab starts again from the first page. A table that another page embeds, such
    /// as a relation manager's, pages with previous and next instead.
    pub fn infinite_scroll(mut self) -> Self {
        self.pagination.mode = PaginationMode::Infinite;
        self
    }

    /// Shows every record on one page, with no page sizes, for a table whose records stay few, such
    /// as a magazine's sections. The page holds at most
    /// [`max_selectable_records`](Self::max_selectable_records), so that the list stays bounded
    /// (D12): when more records match, previous and next page past them.
    pub fn without_pagination(mut self) -> Self {
        self.pagination.paginated = false;
        self.pagination.mode = PaginationMode::Simple;
        self
    }

    /// Sends every record at once, as [`without_pagination`](Self::without_pagination) does, and
    /// lets the browser sort and search them, with no request: a bounded table that a user sorts
    /// and searches often. The filters and tabs still ask the server, which sends every record that
    /// they keep.
    ///
    /// The panel refuses to boot when the browser can't do what the table asks of it: a group, a
    /// sort through a method or through other columns than the column's own, a search through a
    /// method or in a column that no column shows, a mode other than one page, or a
    /// `max_selectable_records` above the row cap, [`MAX_CLIENT_SIDE_RECORDS`].
    pub fn client_side(self) -> Self {
        let mut table = self.without_pagination();
        table.pagination.client_side = true;
        table
    }

    /// Whether the browser sorts and searches the table's records (see
    /// [`client_side`](Self::client_side)).
    pub fn is_client_side(&self) -> bool {
        self.pagination.client_side
    }

    /// Whether the table shows its records over pages, rather than on one
    /// ([`without_pagination`](Self::without_pagination)).
    pub fn is_paginated(&self) -> bool {
        self.pagination.paginated
    }

    /// How the table pages its records.
    pub fn pagination_mode(&self) -> PaginationMode {
        self.pagination.mode
    }

    /// Sets the page sizes that the per-page selector offers, which are the only ones a request may
    /// ask for: a `per_page` that isn't one of them gets the
    /// [default](Self::default_pagination_page_option). No size may be larger than the table's
    /// [`max_selectable_records`](Self::max_selectable_records), which the panel checks at boot.
    ///
    /// # Panics
    ///
    /// When `options` is empty, or holds a size of 0.
    #[track_caller]
    pub fn paginated(mut self, options: impl IntoIterator<Item = u64>) -> Self {
        let mut sizes = Vec::new();
        for size in options {
            assert!(size > 0, "a page size can't be 0");
            if !sizes.contains(&size) {
                sizes.push(size);
            }
        }
        assert!(!sizes.is_empty(), "`paginated` needs at least one page size");
        self.pagination.options = sizes;
        self
    }

    /// Offers "All" after the page sizes: a page of as many records as a selection may hold,
    /// [`max_selectable_records`](Self::max_selectable_records), rather than of every record, which
    /// keeps the page bounded (D12). Past that many records, the pages go on.
    pub fn all_pagination_page_option(mut self) -> Self {
        self.pagination.all_option = true;
        self
    }

    /// Sets the page size of a request that asks for none, or for one that the table doesn't offer.
    /// It must be one of the [`paginated`](Self::paginated) sizes; otherwise the first of them is
    /// the default.
    pub fn default_pagination_page_option(mut self, size: u64) -> Self {
        self.pagination.default_option = Some(size);
        self
    }

    /// Adds links to the first and the last page beside the numbered ones, for a list that runs to
    /// many pages. A list that pages without a total has no last page, and links to the first one
    /// alone.
    pub fn extreme_pagination_links(mut self) -> Self {
        self.pagination.extreme_links = true;
        self
    }

    /// The page sizes that the per-page selector offers, with "All"'s last when the table offers it.
    pub fn pagination_page_options(&self) -> Vec<u64> {
        let mut options = self.pagination.options.clone();
        let all = self.pagination.max_selectable_records;
        if self.pagination.all_option && !options.contains(&all) {
            options.push(all);
        }
        options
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
    /// and the [default](Self::default_per_page) otherwise. A table on one page reads as many
    /// records as a selection may hold.
    pub fn per_page(&self, requested: Option<u64>) -> u64 {
        if !self.pagination.paginated {
            return self.pagination.max_selectable_records;
        }
        requested
            .filter(|size| self.pagination_page_options().contains(size))
            .unwrap_or_else(|| self.default_per_page())
    }

    /// Sets the most records that a bulk action runs on, [`MAX_SELECTABLE_RECORDS`] unless set. The
    /// list offers to select every matching record only when they are no more, and no page is
    /// larger.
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

    /// What the table asks of its pages that it can't have, for `owner`'s boot check: a page size
    /// above the selection cap, a table on one page that pages by cursor, a lazily loaded table that
    /// scrolls infinitely, and a client-side table that the browser couldn't sort or search, or whose
    /// rows pass the row cap.
    pub(super) fn pagination_problems(&self, owner: &str) -> Vec<String> {
        let pagination = &self.pagination;
        let cap = pagination.max_selectable_records;
        let mut problems = Vec::new();
        for size in pagination.options.iter().filter(|&&size| size > cap) {
            problems.push(format!(
                "{owner} can't show {size} records a page: no page may hold more than the {cap} that a selection \
                 may. Lower the page size or raise `max_selectable_records`"
            ));
        }
        if !pagination.paginated && pagination.mode != PaginationMode::Simple {
            problems.push(format!(
                "{owner} shows its records on one page, which pages by no cursor: remove `without_pagination()` or \
                 `{}`",
                match pagination.mode {
                    PaginationMode::Infinite => "infinite_scroll()",
                    _ => "cursor_paginate()",
                },
            ));
        }
        if self.lazy_loaded && pagination.mode == PaginationMode::Infinite {
            problems.push(format!(
                "{owner} can't load its records after its page and scroll infinitely, which appends each page's \
                 records to those it holds: remove `lazy_loaded()` or `infinite_scroll()`"
            ));
        }
        if !pagination.client_side {
            return problems;
        }
        if cap > MAX_CLIENT_SIDE_RECORDS {
            problems.push(format!(
                "{owner} sends its records to the browser at once, at most {MAX_CLIENT_SIDE_RECORDS}: lower \
                 `max_selectable_records({cap})` or remove `client_side()`"
            ));
        }
        if self.has_groups() {
            problems.push(format!(
                "{owner} can't group its records in the browser: remove `groups(..)` or `client_side()`"
            ));
        }
        for sortable in self.sortable_columns() {
            if self.sort_target(sortable) != Some(SortTarget::Columns(vec![sortable])) {
                problems.push(format!(
                    "{owner} can't sort by `{sortable}` in the browser, which sorts a column by its own values: \
                     remove its sort's method or columns, or `client_side()`"
                ));
            }
        }
        if let Some(method) = self.search_method() {
            problems.push(format!(
                "{owner} can't search through `{method}` in the browser: remove `search_by({method:?})` or \
                 `client_side()`"
            ));
        }
        for searched in self.searchable_columns() {
            if !self.iter_columns().any(|column| column.name() == searched) {
                problems.push(format!(
                    "{owner} can't search `{searched}` in the browser, which searches the values that its columns \
                     show: show it in a column or remove `client_side()`"
                ));
            }
        }
        problems
    }

    /// The pagination's part of the table's schema.
    pub(super) fn pagination_schema(&self, table: &mut schema::Table) {
        let pagination = &self.pagination;
        table.pagination_page_options = self.pagination_page_options();
        table.default_pagination_page_option = self.default_per_page();
        table.max_selectable_records = pagination.max_selectable_records;
        table.select_current_page_only = pagination.select_current_page_only;
        table.all_pagination_page_option = pagination.all_option;
        table.without_pagination = !pagination.paginated;
        table.extreme_pagination_links = pagination.extreme_links;
        table.infinite_scroll = pagination.mode == PaginationMode::Infinite;
        table.client_side = pagination.client_side;
        table.count_limit = pagination.count_limit;
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::TextColumn;

    #[test]
    fn tables_page_by_number_unless_another_mode_is_chosen() {
        assert_eq!(Table::<Post>::new().pagination_mode(), PaginationMode::Default);
        assert_eq!(
            Table::<Post>::new().simple_paginate().pagination_mode(),
            PaginationMode::Simple
        );
        assert_eq!(
            Table::<Post>::new().cursor_paginate().pagination_mode(),
            PaginationMode::Cursor
        );
        assert_eq!(
            Table::<Post>::new().infinite_scroll().pagination_mode(),
            PaginationMode::Infinite
        );
        assert!(PaginationMode::Infinite.is_cursor() && PaginationMode::Cursor.is_cursor());
        assert!(!PaginationMode::Simple.is_cursor() && !PaginationMode::Default.is_cursor());
    }

    #[test]
    fn a_page_size_the_table_doesnt_offer_gets_the_default() {
        let table = Table::<Post>::new();
        assert_eq!(table.pagination_page_options(), PER_PAGE_OPTIONS);
        assert_eq!(table.per_page(None), 10);
        assert_eq!(table.per_page(Some(25)), 25);
        assert_eq!(table.per_page(Some(100)), 100);
        for unlisted in [7, 0, 500, MAX_SELECTABLE_RECORDS] {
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
    fn all_is_a_page_of_the_selection_cap() {
        let table = Table::<Post>::new()
            .paginated([25, 50])
            .all_pagination_page_option()
            .max_selectable_records(400);
        assert_eq!(table.pagination_page_options(), [25, 50, 400]);
        assert_eq!(table.per_page(Some(400)), 400);
        assert_eq!(table.per_page(Some(1000)), 25);
        assert!(table.pagination_problems("Subscribers").is_empty());
    }

    #[test]
    fn a_table_on_one_page_reads_up_to_the_selection_cap() {
        let table = Table::<Post>::new().without_pagination().max_selectable_records(200);
        assert!(!table.is_paginated());
        assert_eq!(table.pagination_mode(), PaginationMode::Simple);
        assert_eq!(table.per_page(Some(10)), 200);
        assert_eq!(table.per_page(None), 200);
    }

    #[test]
    fn a_page_is_never_larger_than_a_selection() {
        let problems = Table::<Post>::new()
            .paginated([10, 500])
            .max_selectable_records(250)
            .pagination_problems("Posts");
        assert_eq!(
            problems,
            [
                "Posts can't show 500 records a page: no page may hold more than the 250 that a selection may. Lower \
              the page size or raise `max_selectable_records`"
            ]
        );
        assert!(
            Table::<Post>::new()
                .paginated([10, 500])
                .pagination_problems("Posts")
                .is_empty()
        );
    }

    #[test]
    fn a_table_on_one_page_pages_by_no_cursor() {
        let problems = Table::<Post>::new()
            .without_pagination()
            .infinite_scroll()
            .pagination_problems("Comments");
        assert_eq!(
            problems,
            [
                "Comments shows its records on one page, which pages by no cursor: remove `without_pagination()` or \
              `infinite_scroll()`"
            ]
        );
    }

    #[test]
    fn a_lazily_loaded_table_doesnt_scroll_infinitely() {
        let problems = Table::<Post>::new()
            .lazy_loaded()
            .infinite_scroll()
            .pagination_problems("Subscribers");
        assert_eq!(
            problems,
            [
                "Subscribers can't load its records after its page and scroll infinitely, which appends each page's \
              records to those it holds: remove `lazy_loaded()` or `infinite_scroll()`"
            ]
        );
        assert!(
            Table::<Post>::new()
                .lazy_loaded()
                .pagination_problems("Subscribers")
                .is_empty()
        );
    }

    #[test]
    fn a_client_side_table_asks_only_what_the_browser_can_do() {
        let table = Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE).sortable().searchable(),))
            .client_side();
        assert!(table.is_client_side() && !table.is_paginated());
        assert!(table.pagination_problems("Categories").is_empty());

        let problems = Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE).sortable(),))
            .searchable([Post::BODY])
            .max_selectable_records(5000)
            .client_side()
            .pagination_problems("Categories");
        assert_eq!(
            problems,
            [
                "Categories sends its records to the browser at once, at most 1000: lower \
                 `max_selectable_records(5000)` or remove `client_side()`",
                "Categories can't search `body` in the browser, which searches the values that its columns show: \
                 show it in a column or remove `client_side()`",
            ]
        );
    }

    #[test]
    #[should_panic(expected = "a page size can't be 0")]
    fn a_page_holds_a_record() {
        let _ = Table::<Post>::new().paginated([10, 0]);
    }

    #[test]
    #[should_panic(expected = "at least one page size")]
    fn a_table_offers_a_page_size() {
        let _ = Table::<Post>::new().paginated([]);
    }

    #[test]
    fn the_schema_carries_the_pagination_and_the_selection_limits() {
        let schema = serde_json::to_value(Table::<Post>::new().to_schema()).unwrap();
        assert_eq!(schema["paginationPageOptions"], json!([10, 25, 50, 100]));
        assert_eq!(schema["defaultPaginationPageOption"], json!(10));
        assert_eq!(schema["maxSelectableRecords"], json!(MAX_SELECTABLE_RECORDS));
        for key in [
            "selectCurrentPageOnly",
            "allPaginationPageOption",
            "withoutPagination",
            "extremePaginationLinks",
            "infiniteScroll",
            "clientSide",
        ] {
            assert!(schema.get(key).is_none(), "{key}");
        }

        let table = Table::<Post>::new()
            .paginated([10, 25, 50])
            .default_pagination_page_option(25)
            .all_pagination_page_option()
            .extreme_pagination_links()
            .max_selectable_records(500)
            .select_current_page_only();
        let schema = serde_json::to_value(table.to_schema()).unwrap();
        assert_eq!(schema["paginationPageOptions"], json!([10, 25, 50, 500]));
        assert_eq!(schema["defaultPaginationPageOption"], json!(25));
        assert_eq!(schema["maxSelectableRecords"], json!(500));
        assert_eq!(schema["selectCurrentPageOnly"], json!(true));
        assert_eq!(schema["allPaginationPageOption"], json!(true));
        assert_eq!(schema["extremePaginationLinks"], json!(true));

        let schema = serde_json::to_value(Table::<Post>::new().infinite_scroll().to_schema()).unwrap();
        assert_eq!(schema["infiniteScroll"], json!(true));
        let schema = serde_json::to_value(Table::<Post>::new().client_side().to_schema()).unwrap();
        assert_eq!(schema["clientSide"], json!(true));
        assert_eq!(schema["withoutPagination"], json!(true));
    }
}
