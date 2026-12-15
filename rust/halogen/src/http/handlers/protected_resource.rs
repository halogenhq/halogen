// RFC 9728.

use laravel::http::header;
use laravel::prelude::*;

use crate::ai::oauth::protected_resource_metadata;
use crate::ai::resource_server::{self, mcp_url};
use crate::{Panel, PanelId, PanelUser, mcp};

pub(crate) async fn show<U: PanelUser, I: PanelId>(panel: Inject<Panel<U, I>>) -> laravel::Result<Response> {
    let mcp = panel.ai.mcp.as_ref().ok_or_else(|| laravel::abort(404))?;
    let issuer = (mcp.has_oauth && panel.ai.oauth.is_some()).then(|| panel.root_url(""));
    let metadata = protected_resource_metadata(&mcp_url(&panel), issuer.as_deref(), panel.brand());
    Ok(([(header::CACHE_CONTROL, "public, max-age=3600")], Json(metadata)).into_response())
}

// Under a tenant, the tenant must be one of the user's.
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
