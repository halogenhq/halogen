use std::sync::Arc;

use laravel::prelude::*;
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::{StreamableHttpServerConfig, StreamableHttpService};

use super::server::{Caller, McpServer};
use crate::PanelUser;
use crate::ai::resource_server::insufficient_scope;
use crate::ai::{AiCaller, Credential};
use crate::events::Origin;
use crate::panel::AnyPanel;

// `resource` is the URL that the request called, whose metadata a step-up names.
pub(crate) async fn serve<U: PanelUser>(
    panel: Arc<AnyPanel<U>>,
    caller: AiCaller<U>,
    request: Request,
    resource: String,
) -> laravel::Result<Response> {
    let origin = origin(&panel, &caller).await?;
    origin.enter();
    let caller = Caller { ai: caller, origin };
    let server = Arc::new(McpServer::new(Arc::clone(&panel), caller));
    // The framework's `TrustHosts` checks the Host header, the resource server the Origin, and the
    // credential is a bearer token that a browser never sends on its own.
    let config = StreamableHttpServerConfig::default()
        .disable_allowed_hosts()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_sse_keep_alive(None);
    let service = {
        let server = Arc::clone(&server);
        StreamableHttpService::new(
            move || Ok(Arc::clone(&server)),
            Arc::new(NeverSessionManager::default()),
            config,
        )
    };
    let response = service.handle(request.into_http()).await.into_response();
    Ok(match server.step_up() {
        Some(scope) => insufficient_scope(&resource, &scope),
        None => response,
    })
}

async fn origin<U: PanelUser>(panel: &AnyPanel<U>, caller: &AiCaller<U>) -> laravel::Result<Origin> {
    Ok(match &caller.credential {
        Credential::AccessToken { id, name } => Origin::Mcp {
            client: name.clone(),
            token: id.clone(),
        },
        Credential::Oauth { token, client } => {
            let name = match &panel.ai.oauth {
                Some(oauth) => oauth
                    .connected_clients(&caller.user)
                    .await?
                    .into_iter()
                    .find(|connected| connected.client.id == *client)
                    .map(|connected| connected.client.name),
                None => None,
            };
            Origin::Mcp {
                client: name.unwrap_or_else(|| client.clone()),
                token: token.clone(),
            }
        }
    })
}
