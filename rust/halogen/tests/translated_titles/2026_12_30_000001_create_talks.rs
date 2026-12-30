use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The search folds accents with it.
    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS unaccent").statement().await?;
    }
    tx.schema()
        .create("tracks", |table| {
            table.id();
            table.json("title");
            table.json("notes").nullable();
        })
        .await?;
    tx.schema()
        .create("talks", |table| {
            table.id();
            table.foreign_id("track_id").constrained();
            table.json("title");
            table.string("room");
        })
        .await
}
