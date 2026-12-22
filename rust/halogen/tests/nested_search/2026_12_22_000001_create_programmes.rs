use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The search folds accents with it.
    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS unaccent").statement().await?;
    }
    tx.schema()
        .create("programmes", |table| {
            table.id();
            table.string("name");
            table.boolean("is_embargoed");
        })
        .await?;
    tx.schema()
        .create("talks", |table| {
            table.id();
            table.foreign_id("programme_id").constrained();
            table.string("title");
        })
        .await
}
