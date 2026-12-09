use laravel::db::Transaction;

/// The second factors a member of the team turns on from their profile: the authenticator app's
/// encrypted secret, the last time step it accepted and the recovery codes' encrypted hashes, the
/// email codes' switch, and the passkeys.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.text("app_authentication_secret").nullable();
            table.big_integer("app_authentication_last_step").nullable();
            table.text("app_authentication_recovery_codes").nullable();
            table.boolean("has_email_authentication").default(false);
            table.json("passkeys").nullable();
        })
        .await
}
