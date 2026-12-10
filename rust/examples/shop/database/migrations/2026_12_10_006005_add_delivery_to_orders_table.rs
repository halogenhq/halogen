use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            table.string("shipping_method").default("standard");
            table.boolean("gift_wrap").default(false);
            table.time("deliver_after").nullable();
            table
                .foreign_id("user_id")
                .nullable()
                .references("users")
                .null_on_delete();
        })
        .await
}
