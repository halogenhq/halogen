use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_documents", |table| {
            table.id();
            table.string("document").length(64);
            table.string("record_type").length(100);
            table.string("record_key").length(64);
            // "" for a panel without tenants and for a document without a key, since a unique index takes no NULL as
            // equal to another.
            table.string("tenant").length(64).default("");
            table.string("document_key").length(64).default("");
            table.big_integer("version");
            table.string("disk");
            table.string("path");
            table.string("name");
            table.big_integer("size");
            table.string("made_by").nullable();
            table.timestamps();
            table
                .unique([
                    "document",
                    "record_type",
                    "record_key",
                    "tenant",
                    "document_key",
                    "version",
                ])
                .name("halogen_documents_version_unique");
            table.index(["record_type", "record_key"]);
            table.index(["tenant"]);
        })
        .await?;
    tx.schema()
        .create("halogen_document_sends", |table| {
            table.id();
            table
                .foreign_id("document_id")
                .references("halogen_documents")
                .cascade_on_delete();
            table.string("recipient");
            table.string("sent_by").nullable();
            table.timestamps();
        })
        .await
}
