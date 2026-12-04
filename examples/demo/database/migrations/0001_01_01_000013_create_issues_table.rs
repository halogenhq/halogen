use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("issues", |table| {
            table.id();
            table.integer("number").unique();
            table.string("subject");
            table.string("preheader").nullable();
            table.text("intro").nullable();
            table.json("sections").default("[]");
            table.boolean("track_opens").default(true);
            table.string("status").default("draft");
            table.timestamp("send_at").nullable();
            table.timestamp("sent_at").nullable();
            table.timestamps();

            // The Issues list's sorts.
            table.index(["send_at"]);
            table.index(["sent_at"]);
        })
        .await
}
