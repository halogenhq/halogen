//! The samples of docs/rust/tables/filter-basics.md.

pub mod usage {
    //#region tables/filter-basics/1
    use halogen::HasOptions;
    use halogen::form::{Form, TextInput};
    use halogen::table::{DateFilter, SelectFilter, Table, TernaryFilter, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus};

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
                .columns((TextColumn::new(Order::number).searchable(),))
                .filters((
                    SelectFilter::new(Order::status)
                        .options(OrderStatus::options())
                        .multiple()
                        .default([OrderStatus::Pending, OrderStatus::Processing])
                        .always_visible(),
                    TernaryFilter::new(Order::shipped_at)
                        .name("shipped")
                        .label("Shipped"),
                    DateFilter::new(Order::placed_at).label("Placed"),
                ))
        }
    }
    //#endregion tables/filter-basics/1
}
