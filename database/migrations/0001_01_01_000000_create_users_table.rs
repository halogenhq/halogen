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
            // The second factors: the authenticator app's encrypted secret, the last step it accepted and the
            // recovery codes' encrypted hashes, the email codes' switch, and the passkeys.
            table.text("app_authentication_secret").nullable();
            table.big_integer("app_authentication_last_step").nullable();
            table.text("app_authentication_recovery_codes").nullable();
            table.boolean("has_email_authentication").default(false);
            table.json("passkeys").nullable();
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
