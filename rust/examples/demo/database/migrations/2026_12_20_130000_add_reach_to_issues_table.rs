use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("issues", |table| {
            // How many readers a sent issue goes to, and how many of them its emails have reached so far.
            table.integer("readers").nullable();
            table.integer("reached").nullable();
        })
        .await
}
