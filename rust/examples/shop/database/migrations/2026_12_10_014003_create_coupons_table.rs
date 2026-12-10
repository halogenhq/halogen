use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("coupons", |table| {
            table.id();
            table.foreign_id("store_id").constrained().cascade_on_delete();
            table.string("code").length(32);
            table.integer("percent_off");
            table.timestamps();
            table.unique(["store_id", "code"]);
        })
        .await
}
