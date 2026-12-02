use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
            table.string("status").default("draft");
            table.json("tags").default("[]");
            table.date("expires_on").nullable();
        })
        .await
}
