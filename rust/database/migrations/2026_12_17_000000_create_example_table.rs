use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The application's engine runs the migration. MySQL's and MariaDB's default collations ignore case and accents,
    // which a name that tells them apart can't.
    let exact = matches!(tx.driver(), Driver::MySql | Driver::MariaDb).then_some("utf8mb4_bin");
    tx.schema()
        .create("example", move |table| {
            table.id();
            let name = table.string("name").unique();
            if let Some(collation) = exact {
                name.collation(collation);
            }
            table.timestamps();
        })
        .await
}
