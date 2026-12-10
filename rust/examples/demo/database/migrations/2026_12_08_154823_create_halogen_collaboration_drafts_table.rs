use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_collaboration_drafts", |table| {
            table.ulid("id").primary();
            // MySQL and MariaDB index a key of 3072 bytes and name an index in 64 characters at most.
            table.string("panel").length(64);
            table.string("resource").length(128);
            table.string("record_key");
            table.string("field");
            table.binary("state");
            table.big_integer("version");
            table.timestamps();

            table
                .unique(["panel", "resource", "record_key", "field"])
                .name("halogen_collaboration_drafts_record_field_unique");
            table.index(["panel", "updated_at"]);
        })
        .await?;

    // A binary column is a blob on MySQL and MariaDB, which holds 64 KB, and a long article's state with its history
    // outgrows it.
    if matches!(tx.driver(), Driver::MySql | Driver::MariaDb) {
        tx.query("ALTER TABLE halogen_collaboration_drafts MODIFY state longblob NOT NULL")
            .statement()
            .await?;
    }
    Ok(())
}
