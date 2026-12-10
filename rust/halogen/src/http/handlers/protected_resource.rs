//! The panel's MCP server as a protected resource: its metadata (RFC 9728) at
//! `/.well-known/oauth-protected-resource{panel}/mcp`, and `POST {panel}/mcp` behind the resource
//! server, which answers MCP's challenges to a request without a working credential.

use laravel::http::{StatusCode, header};
use laravel::prelude::*;

use crate::ai::oauth::protected_resource_metadata;
use crate::ai::resource_server::{self, mcp_url};
use crate::http::PanelUser;
use crate::{Panel, PanelId};

/// The protected resource's metadata, `GET /.well-known/oauth-protected-resource{panel}/mcp`: the
/// MCP server's URL, the panel's authorization server when it turned OAuth on, the four scopes and
/// the `Authorization` header as the one way to send a token.
pub(crate) async fn show<U: PanelUser, I: PanelId>(panel: Inject<Panel<U, I>>) -> laravel::Result<Response> {
    let mcp = panel.mcp.as_ref().ok_or_else(|| laravel::abort(404))?;
    let issuer = (mcp.has_oauth && panel.oauth.is_some()).then(|| panel.root_url(""));
    let metadata = protected_resource_metadata(&mcp_url(&panel), issuer.as_deref(), panel.brand());
    Ok(([(header::CACHE_CONTROL, "public, max-age=3600")], Json(metadata)).into_response())
}

/// A call to the panel's MCP server, `POST {panel}/mcp`, which the resource server authenticates
/// first. The server's tools answer an authenticated call once the panel serves them; until then it
/// is `501 Not Implemented`.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    request: Request,
) -> laravel::Result<Response> {
    let mcp = panel.mcp.as_ref().ok_or_else(|| laravel::abort(404))?;
    match resource_server::authenticate(&panel, mcp, &request).await? {
        Err(refusal) => Ok(refusal),
        Ok(_caller) => Ok(StatusCode::NOT_IMPLEMENTED.into_response()),
    }
}
