// RFC 7591. Every client is public: an ID and no secret, with redirect URIs on HTTPS or the loopback address.

use laravel::http::{StatusCode, header};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use super::oauth_consents::server;
use super::oauth_tokens::parsed;
use crate::ai::oauth::{OauthClientRow, OauthError, has_redirect_uris, host_of, https_only};
use crate::{Panel, PanelId, PanelUser};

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

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    request: laravel::Result<Request>,
) -> laravel::Result<Response> {
    let (_, oauth) = server(&panel)?;
    let malformed = OauthError::new("invalid_client_metadata", "the body isn't a client's JSON metadata");
    let request = match parsed(request, malformed.clone())? {
        Ok(request) => request,
        Err(error) => return Ok(error.into_response()),
    };
    let registration: Registration = match request.content().map(|body| serde_json::from_slice(body)) {
        Some(Ok(registration)) => registration,
        _ => return Ok(malformed.into_response()),
    };
    if !has_redirect_uris(&registration.redirect_uris) {
        return Ok(OauthError::new(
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
    let name = registration
        .client_name
        .filter(|name| !name.trim().is_empty())
        .map(|name| name.trim().chars().take(100).collect())
        .unwrap_or_else(|| host_of(&registration.redirect_uris[0]));
    let client = oauth
        .register(OauthClientRow {
            client_id: String::new(),
            name,
            client_uri: https_only(registration.client_uri),
            logo_uri: https_only(registration.logo_uri),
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
    OauthError::new("invalid_client_metadata", description).into_response()
}
