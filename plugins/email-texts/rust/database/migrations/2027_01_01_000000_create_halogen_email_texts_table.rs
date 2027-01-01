use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_email_texts", |table| {
            table.id();
            table.string("email");
            // The key of the text's tenant, or "" for the application's text, since a unique index takes no NULL as
            // equal to another.
            table.string("tenant").default("");
            table.string("locale").length(35);
            table.text("subject");
            table.medium_text("body");
            table.big_integer("revision").default(1);
            table.timestamps();
            table.unique(["tenant", "email", "locale"]);
        })
        .await
}
