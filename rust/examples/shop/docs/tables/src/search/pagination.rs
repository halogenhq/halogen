//! The samples of docs/tables/searching.md.

pub mod pick_page_sizes {
    //#region tables/search/pagination-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((
                    TextColumn::new(Order::number),
                    TextColumn::new(Order::total).money("USD"),
                ))
                .paginated([25, 50, 100])
                .default_pagination_page_option(50)
                .extreme_pagination_links()
        }
    }
    //#endregion tables/search/pagination-1
}

pub mod count_up_limit {
    //#region tables/search/pagination-2
    use halogen::table::{Table, TextColumn};

    use crate::models::*;

    fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns((TextColumn::new(Customer::name),))
            .count_limit(10_000)
            .extreme_pagination_links()
    }
    //#endregion tables/search/pagination-2
}

pub mod page_without_count {
    //#region tables/search/pagination-3
    use halogen::table::{Table, TextColumn};

    use crate::models::*;

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number),))
            .simple_paginate()
    }
    //#endregion tables/search/pagination-3
}

pub mod page_cursor {
    //#region tables/search/pagination-4
    use halogen::table::{SortDirection, Table, TextColumn};

    use crate::models::*;

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::placed_at).date_time(),
            ))
            .cursor_paginate()
            .default_sort(Order::placed_at, SortDirection::Desc)
    }
    //#endregion tables/search/pagination-4
}

pub mod scroll_without_pager {
    //#region tables/search/pagination-5
    use halogen::table::{SortDirection, Table, TextColumn};

    use crate::models::*;

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::placed_at).date_time(),
            ))
            .infinite_scroll()
            .default_sort(Order::placed_at, SortDirection::Desc)
    }
    //#endregion tables/search/pagination-5
}

pub mod show_every_record_one {
    //#region tables/search/pagination-6
    use halogen::table::{Table, TextColumn};

    use crate::models::*;

    pub fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((TextColumn::new(Category::name),))
            .without_pagination()
    }
    //#endregion tables/search/pagination-6
}
