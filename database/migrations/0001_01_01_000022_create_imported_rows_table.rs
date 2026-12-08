use laravel::db::AnyTransaction;

/// The rows that each running import has written, which each write records in its own transaction,
/// so that a chunk of the import that runs again after its worker stopped skips them.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("imported_rows", |table| {
            table.string("import_id").length(26);
            table.big_integer("line");

            table.primary(["import_id", "line"]);
        })
        .await
}
