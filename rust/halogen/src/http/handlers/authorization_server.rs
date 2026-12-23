// RFC 8414, at `/.well-known/oauth-authorization-server{panel}`.

use laravel::http::header;
use laravel::prelude::*;

use super::oauth_consents::server;
use crate::ai::oauth::authorization_server_metadata;
use crate::ai::oauth::enterprise::EnterpriseAuthorization;
use crate::panel::AnyPanel;
use crate::{Panel, PanelId, PanelUser};

pub(crate) async fn show<U: PanelUser, I: PanelId>(panel: Inject<Panel<U, I>>) -> laravel::Result<Response> {
    server(&panel)?;
    let issuer = panel.root_url("");
    // An assertion for the server at another of the application's hosts is refused.
    let takes_assertions = enterprise(&panel) && issuer == panel.canonical_url("");
    let metadata = authorization_server_metadata(&issuer, panel.ai.has_registration, takes_assertions);
    Ok(([(header::CACHE_CONTROL, "public, max-age=3600")], Json(metadata)).into_response())
}

// An identity provider's grant is for the MCP server alone.
pub(crate) fn enterprise<U>(panel: &AnyPanel<U>) -> bool {
    panel.ai.mcp.is_some()
        && laravel::config()
            .get::<EnterpriseAuthorization>()
            .is_some_and(EnterpriseAuthorization::is_enabled)
}
