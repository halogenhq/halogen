use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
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
            // the posts' and the drafts' sorts. The key's comes first: MySQL reads all of a title's
            // posts through the first of these, which then follows the table's own order.
            table.index(["publication_id", "id"]);
            table.index(["publication_id", "created_at"]);
            table.index(["publication_id", "title"]);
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
        })
        .await?;

    // The order that the posts list opens in, of the published posts and of every post: by stage, the
    // latest first and the posts without a date last. Postgres puts those first going down, so its
    // list orders them apart, as its indexes do. When a filter keeps half of the posts, MySQL and
    // MariaDB cost two indexes of the same columns alike and take the first.
    let indexes = match tx.driver() {
        Driver::Postgres => [
            "CREATE INDEX posts_publication_id_published_stage_published_at_id_index \
             ON posts (publication_id, published, stage, (published_at IS NULL), published_at DESC, id DESC)",
            "CREATE INDEX posts_publication_id_stage_published_at_id_published_index \
             ON posts (publication_id, stage, (published_at IS NULL), published_at DESC, id DESC, published)",
        ],
        _ => [
            "CREATE INDEX posts_publication_id_published_stage_published_at_id_index \
             ON posts (publication_id, published, stage, published_at DESC, id DESC)",
            "CREATE INDEX posts_publication_id_stage_published_at_id_published_index \
             ON posts (publication_id, stage, published_at DESC, id DESC, published)",
        ],
    };
    for index in indexes {
        tx.query(index).statement().await?;
    }
    Ok(())
}
