use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("meetups", |table| {
            table.json("speakers").default("[]");
        })
        .await
}
