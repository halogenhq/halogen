use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("publication_id").constrained().cascade_on_delete();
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

            // A title's posts, which every list of the panel starts from, in the order of each of
            // the posts' and the drafts' sorts, and by the Stage filter.
            table.index(["publication_id", "created_at"]);
            table.index(["publication_id", "id"]);
            table.index(["publication_id", "title"]);
            table.index(["publication_id", "stage"]);
            table.index(["publication_id", "published_at"]);
            table.index(["publication_id", "updated_at"]);
            // A writer's posts and drafts.
            table.index(["user_id", "published"]);
            // The other keys: a reviewer's posts, and a section's and a subsection's, which the
            // Category filter and the posts' counts read.
            table.index(["reviewer_id"]);
            table.index(["category_id"]);
            table.index(["subcategory_id"]);
            // The slug that `after_save` checks, and the Cover filter.
            table.index(["slug"]);
            table.index(["cover"]);
            // What is out, and when: the Published filter, the Calendar and the weekly chart.
            table.index(["published_at"]);
            table.index(["published", "published_at"]);
        })
        .await
}
