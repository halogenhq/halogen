use std::sync::Arc;

use laravel::http::HeaderValue;
use laravel::prelude::*;
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::{StreamableHttpServerConfig, StreamableHttpService};

use super::server::{Caller, McpServer};
use crate::PanelUser;
use crate::ai::resource_server::insufficient_scope;
use crate::ai::{AiCaller, Credential};
use crate::events::Origin;
use crate::panel::AnyPanel;

const SESSION: &str = "mcp-session-id";
// How the session's ID of a client that draws documents starts. It opens nothing that a client couldn't declare itself,
// so it is neither signed nor stored.
const DRAWING: &str = "screens.";

// `resource` is the URL that the request called, whose metadata a step-up names.
pub(crate) async fn serve<U: PanelUser>(
    panel: Arc<AnyPanel<U>>,
    caller: AiCaller<U>,
    request: Request,
    resource: String,
) -> laravel::Result<Response> {
    let origin = origin(&caller.credential);
    origin.enter();
    let caller = Caller { ai: caller, origin };
    let session = request.headers().get(SESSION).and_then(|id| id.to_str().ok());
    let is_drawing = session.is_some_and(|id| id.starts_with(DRAWING));
    let server = Arc::new(McpServer::new(Arc::clone(&panel), caller, is_drawing));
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
    let mut response = service.handle(request.into_http()).await.into_response();
    if server.starts_drawing() {
        let id = HeaderValue::from_str(&format!("{DRAWING}{}", laravel::str::ulid()))?;
        response.headers_mut().insert(SESSION, id);
    }
    Ok(match server.step_up() {
        Some(scope) => insufficient_scope(&resource, &scope),
        None => response,
    })
}

fn origin(credential: &Credential) -> Origin {
    match credential {
        Credential::AccessToken { id, name } => Origin::Mcp {
            client: name.clone(),
            token: id.clone(),
        },
        Credential::Oauth { token, name, .. } => Origin::Mcp {
            client: name.clone(),
            token: token.clone(),
        },
    }
}
