use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("deliveries", |table| {
            table.id();
            table.string("title");
        })
        .await?;
    tx.schema()
        .create("parcels", |table| {
            table.uuid("id").primary();
            table.string("title");
            table.soft_deletes();
        })
        .await?;
    tx.schema()
        .create("pallets", |table| {
            table.ulid("id").primary();
            table.string("title");
        })
        .await?;
    tx.schema()
        .create("halogen_access_tokens", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id");
            table.string("panel");
            table.string("name");
            table.string("token_hash").length(64);
            table.json("scopes");
            table.timestamp("expires_at");
            table.timestamp("last_used_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamp("created_at");
        })
        .await
}
