use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("agenda_items", |table| {
            table.id();
            table.foreign_id("meetup_id").constrained().cascade_on_delete();
            table.string("title");
            table.integer("minutes").nullable();
            table.integer("position").default(0);
            table.timestamps();
        })
        .await
}
