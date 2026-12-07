use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("meetups", |table| {
            table.id();
            table
                .foreign_id("venue_id")
                .nullable()
                .references("venues")
                .null_on_delete();
            table.string("title");
            table.string("kind").default("talk");
            table.string("level").default("open");
            table.timestamp("starts_at");
            table.timestamp("ends_at").nullable();
            table.timestamp("registration_closes_at").nullable();
            table.boolean("online").default(false);
            table.string("stream_url").nullable();
            table.string("stream_key").nullable();
            table.integer("capacity").nullable();
            table.integer("reserved_seats").default(0);
            table.boolean("paid").default(false);
            table.big_integer("price").nullable();
            table.json("topics").default("[]");
            table.string("keywords").nullable();
            table.json("languages").default("[]");
            table.json("audiences").default("[]");
            table.json("description").nullable();
            table.json("slides").default("[]");
            table.json("slide_names").default("{}");
            table.json("speakers").default("[]");
            table.timestamp("cancelled_at").nullable();
            table.text("cancellation_reason").nullable();
            table.timestamps();

            // A venue's meetups, and the list's sorts and Upcoming filter.
            table.index(["venue_id"]);
            table.index(["title"]);
            table.index(["starts_at"]);
        })
        .await
}
