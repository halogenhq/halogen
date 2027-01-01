use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_webhook_endpoints", |table| {
            table.id();
            table.string("tenant").nullable();
            table.string("name");
            table.text("url");
            table.json("events");
            table.text("secret");
            table.boolean("is_active").default(true);
            table.big_integer("failures").default(0);
            table.timestamp("failing_since").nullable();
            table.timestamp("disabled_at").nullable();
            table.timestamps();
            table.index("tenant");
        })
        .await?;
    tx.schema()
        .create("halogen_webhook_deliveries", |table| {
            table.uuid("id").primary();
            table
                .foreign_id("endpoint_id")
                .references("halogen_webhook_endpoints")
                .cascade_on_delete();
            table.string("event");
            // The body as it is signed and sent, whose keys a JSON column would put in an order of its own.
            table.long_text("payload");
            table.string("status");
            table.big_integer("attempts").default(0);
            table.integer("response_status").nullable();
            table.timestamp("created_at");
            table.timestamp("finished_at").nullable();
            table.index(["endpoint_id", "created_at"]);
            table.index(["status", "created_at"]);
            table.index("created_at");
        })
        .await?;
    tx.schema()
        .create("halogen_webhook_attempts", |table| {
            table.id();
            table
                .foreign_uuid("delivery_id")
                .references("halogen_webhook_deliveries")
                .cascade_on_delete();
            table.big_integer("number");
            table.integer("response_status").nullable();
            table.text("response_body").nullable();
            table.text("error").nullable();
            table.big_integer("duration_ms");
            table.timestamp("created_at");
            table.index(["delivery_id", "number"]);
        })
        .await
}
