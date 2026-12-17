// RFC 9728: the metadata of the MCP server at the panel's URL and under each tenant, which names the very URL that the
// client called, as the client checks.

use laravel::http::header;
use laravel::prelude::*;

use crate::ai::oauth::protected_resource_metadata;
use crate::ai::resource_server::{self, called_url};
use crate::{Panel, PanelId, PanelUser, mcp};

pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    request: Request,
) -> laravel::Result<Response> {
    panel.ai.mcp.as_ref().ok_or_else(|| laravel::abort(404))?;
    let issuer = panel.ai.oauth.is_some().then(|| panel.root_url(""));
    let metadata = protected_resource_metadata(&called_url(&panel, &request), issuer.as_deref(), panel.brand());
    Ok(([(header::CACHE_CONTROL, "public, max-age=3600")], Json(metadata)).into_response())
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    mut request: Request,
) -> laravel::Result<Response> {
    let mcp = panel.ai.mcp.as_ref().ok_or_else(|| laravel::abort(404))?;
    let caller = match resource_server::authenticate(&panel, mcp, &request).await? {
        Err(refusal) => return Ok(refusal),
        Ok(caller) => caller,
    };
    let resource = called_url(&panel, &request);
    panel.enter_as(&request, &caller.user);
    panel.share_forms(&request).await;
    resource_server::enter_tenant(&panel, &caller, &mut request).await?;
    mcp::serve(panel.erased(), caller, request, resource).await
}
