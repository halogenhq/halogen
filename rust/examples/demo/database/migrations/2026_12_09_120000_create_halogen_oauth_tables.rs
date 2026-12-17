use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_oauth_clients", |table| {
            table.ulid("id").primary();
            table.string("client_id").unique();
            table.string("name");
            table.text("client_uri").nullable();
            table.text("logo_uri").nullable();
            table.json("redirect_uris");
            table.boolean("is_registered");
            table.timestamps();
        })
        .await?;
    tx.schema()
        .create("halogen_oauth_consents", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_ulid("oauth_client_id")
                .references("halogen_oauth_clients")
                .cascade_on_delete();
            table.string("resource");
            table.json("scopes");
            table.string("issuer").nullable();
            table.timestamps();

            table.unique(["user_id", "oauth_client_id", "resource"]);
        })
        .await?;
    tx.schema()
        .create("halogen_oauth_authorization_codes", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_ulid("oauth_client_id")
                .references("halogen_oauth_clients")
                .cascade_on_delete();
            table.string("code_hash").length(64).unique();
            table.text("redirect_uri");
            table.string("code_challenge").length(128);
            table.json("scopes");
            table.string("resource");
            table.timestamp("expires_at");
            table.timestamp("created_at");
        })
        .await?;
    tx.schema()
        .create("halogen_oauth_tokens", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_ulid("oauth_client_id")
                .references("halogen_oauth_clients")
                .cascade_on_delete();
            table.string("token_hash").length(64).unique();
            table.string("refresh_token_hash").length(64).nullable().unique();
            table.json("scopes");
            table.string("resource");
            table.timestamp("expires_at");
            table.timestamp("refresh_expires_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamp("created_at");

            table.index(["user_id", "oauth_client_id"]);
        })
        .await?;
    tx.schema()
        .create("halogen_oauth_identities", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("issuer");
            table.string("tenant").nullable();
            table.string("subject");
            table.timestamp("created_at");

            table.unique(["issuer", "tenant", "subject"]);
        })
        .await
}
