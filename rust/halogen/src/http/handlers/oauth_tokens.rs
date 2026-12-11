//! The token endpoint, `POST {panel}/oauth/token`, and the revocation endpoint, `POST
//! {panel}/oauth/revoke` (RFC 7009), of the panel's OAuth 2.1 server. Both take a public client's
//! `client_id` in a form body, without a session or a CSRF token, and answer JSON with
//! `Cache-Control: no-store`.
//!
//! The token endpoint exchanges an authorization code with its PKCE verifier, a refresh token, which
//! rotates, or an organization's identity provider's assertion for an access token bound to the
//! panel's MCP URL, the RFC 8707 `resource` that each request names. It is throttled per address by
//! its route and per client here.

use laravel::http::{HeaderValue, StatusCode, header};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

use super::oauth_consents::server;
use crate::ai::Grant;
use crate::ai::oauth::enterprise::{self, AssertionRequest, JWT_BEARER};
use crate::ai::oauth::{AuthorizationRequest, OauthError};
use crate::ai::resource_server::mcp_url;
use crate::http::PanelUser;
use crate::{Panel, PanelId};

/// The requests of one client to the token endpoint, whatever its address.
const CLIENT_LIMIT: Limit = Limit::per_minute(60);

/// The token request, `POST {panel}/oauth/token`, for `authorization_code`, `refresh_token` or,
/// with an identity provider configured, `urn:ietf:params:oauth:grant-type:jwt-bearer`.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    request: Request,
) -> laravel::Result<Response> {
    let (mcp, oauth) = server(&panel)?;
    let params = match form(&request) {
        Ok(params) => params,
        Err(error) => return Ok(error.into_response()),
    };
    let Some(client_id) = params.get("client_id") else {
        return Ok(OauthError::invalid_client("the request has no `client_id`").into_response());
    };
    if let Err(too_many) = rate_limit::attempt(&format!("halogen.oauth-token.client:{client_id}"), CLIENT_LIMIT).await?
    {
        let mut response = (StatusCode::TOO_MANY_REQUESTS, [(header::CACHE_CONTROL, "no-store")]).into_response();
        response
            .headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from(too_many.retry_after().as_secs()));
        return Ok(response);
    }
    // An identity provider's grant needs no browser, so a client known by its metadata document may
    // come to the token endpoint first, which then fetches the document as the authorization
    // endpoint does.
    let client = match params.get("grant_type") {
        Some(JWT_BEARER) => oauth.client(mcp, client_id).await,
        _ => oauth.known_client(mcp, client_id).await,
    };
    let client = match client {
        Ok(client) => client,
        Err(error) => return Ok(error.into_response()),
    };
    let resource = mcp_url(&panel);
    let asked_resource = params.get("resource").map(|asked| asked.trim_end_matches('/'));
    let answer = match params.get("grant_type") {
        Some("authorization_code") => match (
            params.get("code"),
            params.get("redirect_uri"),
            params.get("code_verifier"),
        ) {
            (Some(code), Some(redirect_uri), Some(verifier)) => match asked_resource {
                Some(asked) if asked == resource => {
                    oauth
                        .exchange_code(&client, code, redirect_uri, verifier, &resource)
                        .await
                }
                Some(_) => Err(OauthError::new(
                    "invalid_target",
                    "the `resource` isn't this panel's MCP server",
                )),
                None => Err(OauthError::invalid_request("the request has no `resource`")),
            },
            _ => Err(OauthError::invalid_request(
                "the request needs `code`, `redirect_uri` and `code_verifier`",
            )),
        },
        Some("refresh_token") => match (params.get("refresh_token"), asked_resource) {
            (None, _) => Err(OauthError::invalid_request("the request has no `refresh_token`")),
            (Some(_), Some(asked)) if asked != resource => Err(OauthError::new(
                "invalid_target",
                "the `resource` isn't this panel's MCP server",
            )),
            (Some(refresh_token), _) => match params.get("scope").map(str::parse::<Grant>).transpose() {
                Ok(scope) => oauth.refresh(&client, refresh_token, scope, &resource).await,
                Err(_) => Err(OauthError::new(
                    "invalid_scope",
                    "the `scope` names a scope that the panel doesn't have",
                )),
            },
        },
        Some(JWT_BEARER) => match params.get("assertion") {
            Some(assertion) => {
                let issuer = panel.root_url("");
                let asked = AssertionRequest {
                    assertion,
                    client_id: &client.client_id,
                    issuer: &issuer,
                    resource: &resource,
                };
                match enterprise::exchange(&panel, oauth.identities(), &asked, &request.ip().to_string()).await? {
                    Ok(granted) => {
                        oauth
                            .issue_for_issuer(
                                &granted.user,
                                &client,
                                granted.grant,
                                &granted.issuer,
                                &granted.resource,
                            )
                            .await
                    }
                    Err(refusal) => Err(OauthError::new(refusal.error.as_str(), refusal.reason)),
                }
            }
            None => Err(OauthError::invalid_request("the request has no `assertion`")),
        },
        Some(_) => Err(OauthError::new(
            "unsupported_grant_type",
            "the server issues tokens for authorization codes, refresh tokens and identity providers' assertions",
        )),
        None => Err(OauthError::invalid_request("the request has no `grant_type`")),
    };
    Ok(match answer {
        Ok(tokens) => tokens.into_response(),
        Err(error) => error.into_response(),
    })
}

/// The revocation request, `POST {panel}/oauth/revoke` (RFC 7009): it revokes the client's access or
/// refresh token, and answers `200` for a token that is unknown or another client's too.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    request: Request,
) -> laravel::Result<Response> {
    let (mcp, oauth) = server(&panel)?;
    let params = match form(&request) {
        Ok(params) => params,
        Err(error) => return Ok(error.into_response()),
    };
    let client = match params.get("client_id") {
        Some(client_id) => match oauth.known_client(mcp, client_id).await {
            Ok(client) => client,
            Err(error) => return Ok(error.into_response()),
        },
        None => return Ok(OauthError::invalid_client("the request has no `client_id`").into_response()),
    };
    let Some(token) = params.get("token") else {
        return Ok(OauthError::invalid_request("the request has no `token`").into_response());
    };
    oauth.revoke(&client, token).await?;
    Ok(([(header::CACHE_CONTROL, "no-store")], StatusCode::OK).into_response())
}

/// The form body of a token or revocation request, each parameter once. A client that sends a
/// secret, in the body or as HTTP Basic, isn't one that the server knows, since every client is
/// public.
fn form(request: &Request) -> Result<AuthorizationRequest, OauthError> {
    if request.header(header::AUTHORIZATION).is_some() {
        return Err(OauthError::invalid_client(
            "the server's clients are public and send no secret",
        ));
    }
    let body = request.content().map(|body| body.as_ref()).unwrap_or_default();
    let body = std::str::from_utf8(body).map_err(|_| OauthError::invalid_request("the body isn't a form"))?;
    let params =
        AuthorizationRequest::parse(body).map_err(|_| OauthError::invalid_request("a parameter is repeated"))?;
    if params.get("client_secret").is_some() {
        return Err(OauthError::invalid_client(
            "the server's clients are public and send no secret",
        ));
    }
    Ok(params)
}
