//! The samples of docs/rust/resources/stale-saves.md.

pub mod add_save_counter {
    //#region resources/stale-saves/1
    use laravel::db::Transaction;

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        tx.schema()
            .alter("orders", |table| {
                table.big_integer("lock_version").default(0);
            })
            .await
    }
    //#endregion resources/stale-saves/1
}

pub mod add_save_counter_2 {
    //#region resources/stale-saves/2
    use halogen::form::{Form, TextInput, Textarea};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        version = Order::lock_version
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                Textarea::new(Order::notes).rows(3),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion resources/stale-saves/2
}
