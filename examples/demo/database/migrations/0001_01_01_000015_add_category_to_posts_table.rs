use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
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
        })
        .await
}
