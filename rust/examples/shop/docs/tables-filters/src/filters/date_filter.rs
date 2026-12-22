//! The samples of docs/tables/filters.md.

pub mod usage {
    //#region tables/filters/date-filter-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{DateFilter, Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((
                    TextColumn::new(Order::number).searchable(),
                    TextColumn::new(Order::placed_at).date_time().sortable(),
                ))
                .filters((DateFilter::new(Order::placed_at).label("Placed"),))
        }
    }
    //#endregion tables/filters/date-filter-1
}

pub mod time {
    use crate::models::Order;
    use halogen::table::{DateFilter, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.filters((
            //#region tables/filters/date-filter-5
            DateFilter::<Order>::new(Order::placed_at)
                .label("Placed")
                .time(),
            //#endregion tables/filters/date-filter-5
        ))
    }
}
