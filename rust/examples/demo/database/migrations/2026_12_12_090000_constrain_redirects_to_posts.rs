use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // A post deleted while nothing held its kept links to it leaves them behind, which the key would refuse.
    tx.query("DELETE FROM redirects WHERE post_id IS NOT NULL AND post_id NOT IN (SELECT id FROM posts)")
        .statement()
        .await?;
    // The plugin's earlier table holds `post_id` signed, which MySQL and MariaDB don't key to the posts' unsigned `id`.
    if matches!(tx.driver(), Driver::MySql | Driver::MariaDb) {
        tx.schema()
            .alter("redirects", |table| {
                table.foreign_id("post_id").nullable().change();
            })
            .await?;
    }
    tx.schema()
        .alter("redirects", |table| {
            table
                .foreign(["post_id"])
                .references("posts", ["id"])
                .cascade_on_delete();
        })
        .await
}
