//! The samples of docs/tables/sorting-and-pagination.md.

pub mod pick_page_sizes {
    use crate::models::*;
    use halogen::table::{Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/search/pagination-1
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .paginated([25, 50, 100])
            .default_pagination_page_option(50)
        //#endregion tables/search/pagination-1
    }
}

pub mod all_records {
    use crate::models::*;
    use halogen::table::{Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/sorting-and-pagination/all-records
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .paginated([25, 50])
            .all_pagination_page_option()
        //#endregion tables/sorting-and-pagination/all-records
    }
}

pub mod extreme_links {
    use crate::models::*;
    use halogen::table::{Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/sorting-and-pagination/extreme-links
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .extreme_pagination_links()
        //#endregion tables/sorting-and-pagination/extreme-links
    }
}

pub mod count_up_limit {
    use crate::models::*;
    use halogen::table::{Table, TextColumn};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        //#region tables/search/pagination-2
        table
            .columns((TextColumn::new(Customer::name),))
            .count_limit(10_000)
        //#endregion tables/search/pagination-2
    }
}

pub mod page_without_count {
    use crate::models::*;
    use halogen::table::{Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/search/pagination-3
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .simple_paginate()
        //#endregion tables/search/pagination-3
    }
}

pub mod page_cursor {
    use crate::models::*;
    use halogen::table::{SortDirection, Table, TextColumn};
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/search/pagination-4
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::placed_at).date_time(),
            ))
            .cursor_paginate()
            .default_sort(Order::placed_at, SortDirection::Desc)
        //#endregion tables/search/pagination-4
    }
}

pub mod scroll_without_pager {
    use crate::models::*;
    use halogen::table::{SortDirection, Table, TextColumn};
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/search/pagination-5
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::placed_at).date_time(),
            ))
            .infinite_scroll()
            .default_sort(Order::placed_at, SortDirection::Desc)
        //#endregion tables/search/pagination-5
    }
}

pub mod show_every_record_one {
    use crate::models::*;
    use halogen::table::{Table, TextColumn};
    pub fn table(table: Table<Category>) -> Table<Category> {
        //#region tables/search/pagination-6
        table
            .columns((TextColumn::new(Category::name),))
            .without_pagination()
        //#endregion tables/search/pagination-6
    }
}

pub mod selection_limit {
    use crate::models::*;
    use halogen::table::{Table, TextColumn};
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/sorting-and-pagination/selection-limit
        table
            .columns((TextColumn::new(Order::number),))
            .max_selectable_records(200)
        //#endregion tables/sorting-and-pagination/selection-limit
    }
}

pub mod current_page_only {
    use crate::models::*;
    use halogen::table::{Table, TextColumn};
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/sorting-and-pagination/current-page-only
        table
            .columns((TextColumn::new(Order::number),))
            .select_current_page_only()
        //#endregion tables/sorting-and-pagination/current-page-only
    }
}

pub mod lazy_loaded {
    use crate::models::*;
    use halogen::table::{Table, TextColumn};
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/sorting-and-pagination/lazy-loaded
        table
            .columns((TextColumn::new(Order::number),))
            .lazy_loaded()
        //#endregion tables/sorting-and-pagination/lazy-loaded
    }
}
