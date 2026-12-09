use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("issues", |table| {
            table.id();
            table.foreign_id("publication_id").constrained().cascade_on_delete();
            table.integer("number");
            table.string("subject");
            table.string("preheader").nullable();
            table.text("intro").nullable();
            table.json("sections").default("[]");
            table.boolean("track_opens").default(true);
            table.string("status").default("draft");
            table.timestamp("send_at").nullable();
            table.timestamp("sent_at").nullable();
            table.timestamps();

            // Each title numbers its own newsletter's issues.
            table.unique(["publication_id", "number"]);
            // The Issues list's sorts.
            table.index(["send_at"]);
            table.index(["sent_at"]);
        })
        .await
}
