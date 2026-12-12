use std::sync::Arc;

use laravel::prelude::*;
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::{StreamableHttpServerConfig, StreamableHttpService};

use super::server::McpServer;
use crate::http::PanelUser;
use crate::panel::AnyPanel;

/// Answers an authenticated call to the panel's MCP server: the streamable HTTP transport's
/// stateless mode, which keeps no session between requests and answers each with one JSON body.
pub(crate) async fn serve<U: PanelUser>(panel: &AnyPanel<U>, request: Request) -> Response {
    let server = Arc::new(McpServer::new(panel));
    // The framework's `TrustHosts` checks the Host header, the resource server the Origin, and the
    // credential is a bearer token that a browser never sends on its own.
    let config = StreamableHttpServerConfig::default()
        .disable_allowed_hosts()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_sse_keep_alive(None);
    let service = StreamableHttpService::new(
        move || Ok(Arc::clone(&server)),
        Arc::new(NeverSessionManager::default()),
        config,
    );
    service.handle(request.into_http()).await.into_response()
}
