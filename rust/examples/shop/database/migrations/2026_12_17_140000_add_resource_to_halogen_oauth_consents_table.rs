//#region upgrade/0-5/consent-resource
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Halogen 0.4 issued tokens for the MCP server alone, at the panel's URL.
    let mcp = format!("{}/admin/mcp", laravel::config().app.url.trim_end_matches('/'));
    tx.schema()
        .alter("halogen_oauth_consents", |table| {
            table.string("resource").default(mcp.as_str());
            table.unique(["user_id", "oauth_client_id", "resource"]);
            table.drop_unique(["user_id", "oauth_client_id"]);
        })
        .await
}
//#endregion upgrade/0-5/consent-resource
