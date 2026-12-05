use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            table.string("role");
            table.text("bio").nullable();
            table.string("avatar").nullable();
            table.string("locale").length(5).default("en");
            table.string("timezone").nullable();
            table.string("api_token").nullable();
            table.timestamps();

            // The Staff list's sort and its Verified filter.
            table.index(["name"]);
            table.index(["email_verified_at"]);
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
