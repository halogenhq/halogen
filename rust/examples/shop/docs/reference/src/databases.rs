//! The samples of docs/rust/reference/databases.md.

pub mod postgresql {
    //#region reference/databases/1
    use laravel::db::{Driver, Transaction};

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        if tx.driver() == Driver::Postgres {
            tx.query("CREATE EXTENSION IF NOT EXISTS unaccent")
                .statement()
                .await?;
        }
        Ok(())
    }
    //#endregion reference/databases/1
}

pub mod sorting {
    //#region reference/databases/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Collation, Nulls, Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                TextColumn::new(Order::number)
                    .sortable()
                    .searchable()
                    .without_search_folding()
                    .sort_collation(Collation::Binary),
                TextColumn::new(Order::shipped_at)
                    .date_time()
                    .sortable()
                    .sort_nulls(Nulls::First),
            ))
        }
    }
    //#endregion reference/databases/2
}
