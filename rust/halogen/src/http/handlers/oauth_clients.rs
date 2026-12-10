//! Dynamic Client Registration (RFC 7591), `POST {panel}/oauth/register`, which
//! [`Mcp::dynamic_client_registration`](crate::ai::Mcp::dynamic_client_registration) turns on as a
//! fallback for MCP clients without a Client ID Metadata Document. Every client is public: it gets an
//! ID and no secret, and redirect URIs that are HTTPS, or HTTP on the loopback address, as a native
//! client's are.

use laravel::http::{StatusCode, header};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use super::oauth_consents::server;
use crate::ai::oauth::{OAuthClientRow, OAuthError, host_of};
use crate::http::PanelUser;
use crate::{Panel, PanelId};

/// How many redirect URIs one client may register.
const MAX_REDIRECT_URIS: usize = 10;

/// The metadata that a client registers with, of RFC 7591's that the server reads.
#[derive(Deserialize)]
struct Registration {
    #[serde(default)]
    redirect_uris: Vec<String>,
    client_name: Option<String>,
    client_uri: Option<String>,
    logo_uri: Option<String>,
    token_endpoint_auth_method: Option<String>,
    grant_types: Option<Vec<String>>,
    response_types: Option<Vec<String>>,
}

/// Registers a client, `POST {panel}/oauth/register`, from its JSON metadata, and answers `201` with
/// its ID, or `400` with `invalid_redirect_uri` or `invalid_client_metadata`.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    request: Request,
) -> laravel::Result<Response> {
    let (_, oauth) = server(&panel)?;
    let registration: Registration = match request.content().map(|body| serde_json::from_slice(body)) {
        Some(Ok(registration)) => registration,
        _ => return Ok(invalid_metadata("the body isn't a client's JSON metadata")),
    };
    if registration.redirect_uris.is_empty()
        || registration.redirect_uris.len() > MAX_REDIRECT_URIS
        || !registration.redirect_uris.iter().all(|uri| is_redirect_uri(uri))
    {
        return Ok(OAuthError::new(
            "invalid_redirect_uri",
            "a client registers one to ten redirect URIs, each HTTPS or HTTP on the loopback address, without a fragment",
        )
        .into_response());
    }
    if registration
        .token_endpoint_auth_method
        .as_deref()
        .is_some_and(|method| method != "none")
    {
        return Ok(invalid_metadata(
            "every client is public: its `token_endpoint_auth_method` is `none`",
        ));
    }
    let grant_types = registration
        .grant_types
        .unwrap_or_else(|| vec!["authorization_code".to_owned()]);
    if !grant_types
        .iter()
        .all(|grant| matches!(grant.as_str(), "authorization_code" | "refresh_token"))
    {
        return Ok(invalid_metadata(
            "a client may use the authorization code and the refresh token alone",
        ));
    }
    if registration
        .response_types
        .as_ref()
        .is_some_and(|types| types.iter().any(|kind| kind != "code"))
    {
        return Ok(invalid_metadata("the server issues authorization codes alone"));
    }
    let https = |uri: Option<String>| uri.filter(|uri| uri.starts_with("https://"));
    let name = registration
        .client_name
        .filter(|name| !name.trim().is_empty())
        .map(|name| name.trim().chars().take(100).collect())
        .unwrap_or_else(|| host_of(&registration.redirect_uris[0]));
    let client = oauth
        .register(OAuthClientRow {
            client_id: String::new(),
            name,
            client_uri: https(registration.client_uri),
            logo_uri: https(registration.logo_uri),
            redirect_uris: registration.redirect_uris,
            is_registered: true,
        })
        .await?;
    let body = json!({
        "client_id": client.client_id,
        "client_id_issued_at": laravel::now().timestamp().as_second(),
        "client_name": client.name,
        "redirect_uris": client.redirect_uris,
        "token_endpoint_auth_method": "none",
        "grant_types": grant_types,
        "response_types": ["code"],
    });
    Ok((StatusCode::CREATED, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response())
}

fn invalid_metadata(description: &str) -> Response {
    OAuthError::new("invalid_client_metadata", description).into_response()
}

/// Whether `uri` may be a registered client's redirect URI: HTTPS, or HTTP on the loopback address,
/// with a host and without a fragment.
fn is_redirect_uri(uri: &str) -> bool {
    let host = host_of(uri);
    !uri.contains('#')
        && !uri.chars().any(char::is_whitespace)
        && !host.is_empty()
        && match uri.split_once("://").map(|(scheme, _)| scheme) {
            Some("https") => true,
            Some("http") => matches!(host.as_str(), "127.0.0.1" | "::1" | "localhost"),
            _ => false,
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_redirect_uri_is_https_or_on_the_loopback_address() {
        assert!(is_redirect_uri("https://chatgpt.com/connector_platform_oauth_redirect"));
        assert!(is_redirect_uri("http://127.0.0.1:3000/callback"));
        assert!(is_redirect_uri("http://localhost:6274/oauth/callback"));
        assert!(!is_redirect_uri("http://evil.test/callback"));
        assert!(!is_redirect_uri("https://claude.ai/callback#fragment"));
        assert!(!is_redirect_uri("javascript:alert(1)"));
        assert!(!is_redirect_uri("/relative"));
    }
}
