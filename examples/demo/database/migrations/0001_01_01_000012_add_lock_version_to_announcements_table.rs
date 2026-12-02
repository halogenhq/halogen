use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("announcements", |table| {
            table.big_integer("lock_version").default(0);
        })
        .await
}
