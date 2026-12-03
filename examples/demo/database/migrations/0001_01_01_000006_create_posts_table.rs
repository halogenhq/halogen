use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_id("reviewer_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table
                .foreign_id("category_id")
                .nullable()
                .references("categories")
                .null_on_delete();
            table
                .foreign_id("subcategory_id")
                .nullable()
                .references("categories")
                .null_on_delete();
            table.string("title");
            table.string("slug");
            table.string("seo_title").nullable();
            table.text("excerpt").nullable();
            table.long_text("content").nullable();
            table.string("cover").nullable();
            table.boolean("cover_licensed").default(false);
            table.string("stage").default("draft");
            table.boolean("published").default(false);
            table.timestamp("published_at").nullable();
            table.date("expires_on").nullable();
            table.string("visibility").default("public");
            table.boolean("comments_enabled").default(true);
            table.boolean("featured").default(false);
            table.integer("reading_time").nullable();
            table.big_integer("fee").nullable();
            table.string("canonical_url").nullable();
            table.big_integer("lock_version").default(0);
            table.timestamps();

            table.index(["user_id", "published"]);
        })
        .await
}
