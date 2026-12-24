// RFC 6749's token endpoint and RFC 7009's revocation. An access token is bound to the URL that its authorization
// request named (RFC 8707): the panel's MCP server or its HTTP API, at the panel's URL or under a tenant.

use laravel::http::{HeaderValue, StatusCode, header};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

use super::authorization_server;
use super::oauth_consents::server;
use crate::ai::Grant;
use crate::ai::oauth::enterprise::{self, AssertionRequest, JWT_BEARER};
use crate::ai::oauth::servers::{Server, ServerUrls};
use crate::ai::oauth::{AuthorizationRequest, MALFORMED, OauthError};
use crate::{Panel, PanelId, PanelUser};

const CLIENT_LIMIT: Limit = Limit::per_minute(60);

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    request: laravel::Result<Request>,
) -> laravel::Result<Response> {
    let oauth = server(&panel)?;
    let has_registration = panel.ai.has_registration;
    let request = match parsed(request, OauthError::invalid_request(MALFORMED))? {
        Ok(request) => request,
        Err(error) => return Ok(error.into_response()),
    };
    let params = match form(&request) {
        Ok(params) => params,
        Err(error) => return Ok(error.into_response()),
    };
    let Some(client_id) = params.get("client_id") else {
        return Ok(OauthError::invalid_client("the request has no `client_id`").into_response());
    };
    // An identity provider's grant needs no browser, so a client known by its metadata document may
    // come to the token endpoint first, which then fetches the document as the authorization
    // endpoint does. A server without one fetches nothing for a request that anyone may send.
    let has_identity_provider = authorization_server::enterprise(&panel);
    let client = match params.get("grant_type") {
        Some(JWT_BEARER) if has_identity_provider => oauth.client(has_registration, client_id).await,
        _ => oauth.known_client(has_registration, client_id).await,
    };
    let client = match client {
        Ok(client) => client,
        Err(error) => return Ok(error.into_response()),
    };
    // Counted once the client is known, so that made-up IDs neither spend a client's budget nor fill the cache.
    let key = format!("halogen.oauth-token.client:{}", client.client_id);
    if let Err(too_many) = rate_limit::attempt(&key, CLIENT_LIMIT).await? {
        let mut response = (StatusCode::TOO_MANY_REQUESTS, [(header::CACHE_CONTROL, "no-store")]).into_response();
        response
            .headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from(too_many.retry_after().as_secs()));
        return Ok(response);
    }
    let servers = ServerUrls::of(&panel);
    let asked_resource = params.get("resource").map(|asked| asked.trim_end_matches('/'));
    let answer = match params.get("grant_type") {
        Some("authorization_code") => match (
            params.get("code"),
            params.get("redirect_uri"),
            params.get("code_verifier"),
        ) {
            (Some(code), Some(redirect_uri), Some(verifier)) => match asked_resource {
                Some(asked) => {
                    oauth
                        .exchange_code(&client, code, redirect_uri, verifier, asked, &servers)
                        .await
                }
                None => Err(OauthError::invalid_request("the request has no `resource`")),
            },
            _ => Err(OauthError::invalid_request(
                "the request needs `code`, `redirect_uri` and `code_verifier`",
            )),
        },
        Some("refresh_token") => match params.get("refresh_token") {
            None => Err(OauthError::invalid_request("the request has no `refresh_token`")),
            Some(refresh_token) => match params.get("scope").map(str::parse::<Grant>).transpose() {
                Ok(scope) => {
                    oauth
                        .refresh(&client, refresh_token, scope, asked_resource, &servers)
                        .await
                }
                Err(_) => Err(OauthError::new(
                    "invalid_scope",
                    "the `scope` names a scope that the panel doesn't have",
                )),
            },
        },
        // An identity provider's grant is for the MCP server at the panel's URL alone.
        Some(JWT_BEARER) if has_identity_provider => match params.get("assertion") {
            Some(assertion) => {
                let issuer = panel.canonical_url("");
                let resource = Server::Mcp.canonical_url(&panel);
                let asked = AssertionRequest {
                    assertion,
                    client_id: &client.client_id,
                    client_name: &client.name,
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

// RFC 7009 answers `200` for an unknown token or another client's too.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    request: laravel::Result<Request>,
) -> laravel::Result<Response> {
    let oauth = server(&panel)?;
    let request = match parsed(request, OauthError::invalid_request(MALFORMED))? {
        Ok(request) => request,
        Err(error) => return Ok(error.into_response()),
    };
    let params = match form(&request) {
        Ok(params) => params,
        Err(error) => return Ok(error.into_response()),
    };
    let client = match params.get("client_id") {
        Some(client_id) => match oauth.known_client(panel.ai.has_registration, client_id).await {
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

// Every client is public, so one that sends a secret isn't known.
// The extractor refuses a body that doesn't parse, which would answer an error page. Its other errors, as of a body that
// is too large, stay.
pub(super) fn parsed(
    request: laravel::Result<Request>,
    malformed: OauthError,
) -> laravel::Result<Result<Request, OauthError>> {
    match request {
        Ok(request) => Ok(Ok(request)),
        Err(error) if error.status() == StatusCode::BAD_REQUEST => Ok(Err(malformed)),
        Err(error) => Err(error),
    }
}

fn form(request: &Request) -> Result<AuthorizationRequest, OauthError> {
    if request.header(header::AUTHORIZATION).is_some() {
        return Err(OauthError::invalid_client(
            "the server's clients are public and send no secret",
        ));
    }
    let body = request.content().map(|body| body.as_ref()).unwrap_or_default();
    let body = std::str::from_utf8(body).map_err(|_| OauthError::invalid_request(MALFORMED))?;
    let params = AuthorizationRequest::parse(body).map_err(OauthError::invalid_request)?;
    if params.get("client_secret").is_some() {
        return Err(OauthError::invalid_client(
            "the server's clients are public and send no secret",
        ));
    }
    Ok(params)
}
