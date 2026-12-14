//! The panel's MCP server as a protected resource: its metadata (RFC 9728) at
//! `/.well-known/oauth-protected-resource{panel}/mcp`, and `POST {panel}/mcp` behind the resource
//! server, which answers MCP's challenges to a request without a working credential.

use laravel::http::header;
use laravel::prelude::*;

use crate::ai::oauth::protected_resource_metadata;
use crate::ai::resource_server::{self, mcp_url};
use crate::http::PanelUser;
use crate::{Panel, PanelId, mcp};

/// The protected resource's metadata, `GET /.well-known/oauth-protected-resource{panel}/mcp`: the
/// MCP server's URL, the panel's authorization server when it turned OAuth on, the four scopes and
/// the `Authorization` header as the one way to send a token.
pub(crate) async fn show<U: PanelUser, I: PanelId>(panel: Inject<Panel<U, I>>) -> laravel::Result<Response> {
    let mcp = panel.ai.mcp.as_ref().ok_or_else(|| laravel::abort(404))?;
    let issuer = (mcp.has_oauth && panel.ai.oauth.is_some()).then(|| panel.root_url(""));
    let metadata = protected_resource_metadata(&mcp_url(&panel), issuer.as_deref(), panel.brand());
    Ok(([(header::CACHE_CONTROL, "public, max-age=3600")], Json(metadata)).into_response())
}

/// A call to the panel's MCP server, `POST {panel}/mcp`, or under a tenant, `POST
/// {panel}/{tenant}/mcp`, which the resource server authenticates before the server answers it.
/// Under a tenant, the tenant must be one of the user's, as the panel's membership check finds it,
/// and every tool then reaches its records alone.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    mut request: Request,
) -> laravel::Result<Response> {
    let mcp = panel.ai.mcp.as_ref().ok_or_else(|| laravel::abort(404))?;
    let caller = match resource_server::authenticate(&panel, mcp, &request).await? {
        Err(refusal) => return Ok(refusal),
        Ok(caller) => caller,
    };
    panel.enter_as(&request, &caller.user);
    panel.layout.form_defaults.share();
    if let Some(members) = panel.tenancy.members() {
        panel.tenancy.routing(panel.root_url(""), &panel.path).enter();
        let has_tenant = request
            .current_route()
            .is_some_and(|route| route.param("tenant").is_some());
        if has_tenant {
            members
                .identify(&mut request, &caller.user, panel.tenancy.attribute())
                .await?;
        }
    }
    mcp::serve(panel.erased(), caller, request).await
}
