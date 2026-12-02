//! How a table pages through its records: by page number, with a per-page selector, or by cursor.

use super::Table;

/// The page sizes that the per-page selector offers. The first one is the default.
pub const PER_PAGE_OPTIONS: [u64; 4] = [10, 25, 50, 100];

/// The most records a page holds, whatever `per_page` a request asks for.
pub const MAX_PER_PAGE: u64 = 100;

/// How a table moves between pages, as Filament's `PaginationMode` names it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PaginationMode {
    /// Numbered pages with a total, read from `page`.
    #[default]
    Default,
    /// Previous and next pages after an opaque `cursor`, without counting the records.
    Cursor,
}

impl<M: 'static> Table<M> {
    /// Pages with previous and next only, after a cursor rather than an offset, so that deep pages
    /// stay fast and the table never counts its records.
    ///
    /// A cursor holds the sorted column's value, which can't be NULL: in a cursor-paginated table,
    /// only make columns that never hold NULL sortable.
    pub fn cursor_paginate(mut self) -> Self {
        self.pagination_mode = PaginationMode::Cursor;
        self
    }

    pub fn pagination_mode(&self) -> PaginationMode {
        self.pagination_mode
    }

    /// The page size for a request's `per_page`: the first of [`PER_PAGE_OPTIONS`] when it asks
    /// for none, and between 1 and [`MAX_PER_PAGE`] otherwise.
    pub fn per_page(&self, requested: Option<u64>) -> u64 {
        requested.map_or(PER_PAGE_OPTIONS[0], |per_page| per_page.clamp(1, MAX_PER_PAGE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn tables_page_by_number_unless_cursor_paginated() {
        assert_eq!(Table::<Post>::new().pagination_mode(), PaginationMode::Default);
        assert_eq!(
            Table::<Post>::new().cursor_paginate().pagination_mode(),
            PaginationMode::Cursor
        );
    }

    #[test]
    fn per_page_defaults_to_the_first_option_and_is_capped() {
        let table = Table::<Post>::new();
        assert_eq!(table.per_page(None), 10);
        assert_eq!(table.per_page(Some(25)), 25);
        assert_eq!(table.per_page(Some(7)), 7);
        assert_eq!(table.per_page(Some(0)), 1);
        assert_eq!(table.per_page(Some(500)), MAX_PER_PAGE);
    }
}
