use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("meetups", |table| {
            table.string("level").default("open");
            table.json("languages").default("[]");
            table.boolean("paid").default(false);
        })
        .await
}
