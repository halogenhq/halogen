use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("site_name");
            table.string("tagline").nullable();
            table.string("contact_email");
            table.boolean("comments_enabled_by_default").default(true);
            table.text("structured_data").nullable();
            table.timestamps();
        })
        .await
}
