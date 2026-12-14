//! The samples of docs/rust/tables/large-tables.md.

pub mod stop_count_early {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Customer>) -> Table<Customer> {
        //#region tables/large-tables/2
        table.count_limit(10_000)
        //#endregion tables/large-tables/2
    }
}

pub mod page_keyset {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/large-tables/3
        table
            .cursor_paginate()
            .default_sort(Order::placed_at, SortDirection::Desc)
        //#endregion tables/large-tables/3
    }
}

pub mod search_through_index {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Customer>) -> Table<Customer> {
        //#region tables/large-tables/4
        table
            .columns((TextColumn::new(Customer::email).searchable(),))
            .search_mode(SearchMode::Trigram)
        //#endregion tables/large-tables/4
    }
}

pub mod show_list_records {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Customer>) -> Table<Customer> {
        //#region tables/large-tables/5
        table
            .columns((TextColumn::new(Customer::email).searchable(),))
            .count_limit(10_000)
            .lazy_loaded()
        //#endregion tables/large-tables/5
    }
}
