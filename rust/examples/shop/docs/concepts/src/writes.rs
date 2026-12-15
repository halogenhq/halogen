//! The samples of docs/rust/concepts/writes.md.

pub mod hooks_write_events {
    //#region concepts/writes/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        /// An order that left the warehouse stays on the books: cancel it instead.
        async fn before_delete(order: &Order, _user: &User) -> laravel::Result<()> {
            if !order.status.is_open() {
                return Err(laravel::abort_with(
                    409,
                    format!("Order #{} has shipped. Cancel it instead.", order.number),
                ));
            }
            Ok(())
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion concepts/writes/1
}
