//! The panel's OAuth 2.1 authorization server, as MCP's authorization spec profiles it, which
//! [`Mcp::oauth`] turns on: how MCP hosts such as Claude and ChatGPT connect as a user, with the
//! user's consent and revocation per client.
//!
//! - **Grants:** the authorization code with PKCE (`S256`) alone, the refresh token, which rotates on
//!   every use, and the JWT bearer grant of an organization's identity provider. No implicit or
//!   password grant, and no `offline_access`.
//! - **Clients:** a client's `client_id` is the HTTPS URL of its Client ID Metadata Document, which
//!   the server fetches, and with [`Mcp::dynamic_client_registration`] a client may register itself
//!   (RFC 7591) instead. Every client is public, and a redirect URI matches exactly.
//! - **Tokens:** opaque, stored as their SHA-256 alone, so that the resource server finds one with a
//!   single lookup and a revocation holds at the next call. An access token lives an hour and is
//!   bound to the panel's MCP URL, the RFC 8707 `resource` that every request names.
//! - **Consent:** the panel's consent page, where the user may untick scopes and narrow them to some
//!   resources. A consent is kept per user and client, so a client asks again only for a scope it
//!   didn't have, and the account page revokes it with the client's tokens. An identity provider's
//!   grant keeps a consent marked with its issuer, which the account page lists and revokes alike.
//! - **Revocations hold:** every token stands on a consent. A token is stored first and then checked
//!   against its consent, which a revocation deletes before it revokes the tokens, and a refresh
//!   token rotates in one transaction, so that no token issued while a user revokes a client, or
//!   while a replayed refresh token revokes the client's tokens, stays active.
//!
//! The server stands on laravel-rust's public API until the framework ships its own (U37), when the
//! panel moves to it and this module goes.

mod authorization;
pub mod client_metadata;
pub mod enterprise;
mod metadata;
mod store;

use std::fmt;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use laravel::http::{StatusCode, header};
use laravel::prelude::*;
use laravel::time::{SignedDuration, ToSpan};
use serde::Serialize;
use sha2::{Digest, Sha256};

pub(crate) use authorization::{AuthorizationError, AuthorizationRequest, PendingAuthorization, redirect_with};
pub(crate) use metadata::{authorization_server_metadata, protected_resource_metadata};
pub use store::{
    AuthorizationCode, AuthorizationCodeRow, ConnectedClient, Consent, OAuthClient, OAuthClientRow, OAuthCredential,
    OAuthStore, OAuthToken, OAuthTokenRow,
};

use self::client_metadata::ClientMetadataError;
use self::enterprise::{EnterpriseIdentities, EnterpriseIdentityStore};
use self::store::{Store, UserOAuthStore};
use super::{Grant, Mcp};
use crate::events::{self, AiClientAuthorized, AiClientRevoked, AiScopeElevated};

/// How long an access token works: an hour, after which the client refreshes it.
pub const ACCESS_TOKEN_LIFETIME: SignedDuration = SignedDuration::from_hours(1);

/// How long a refresh token works unless it is used first: 30 days.
const REFRESH_TOKEN_DAYS: i64 = 30;

/// How long an authorization code works: five minutes.
const CODE_LIFETIME: SignedDuration = SignedDuration::from_mins(5);

/// How many random letters and digits make an access token, a refresh token or a code. A token is
/// shorter than a personal access token, so that the resource server tells them apart by length.
const SECRET_LENGTH: usize = 64;

const _: () = assert!(
    SECRET_LENGTH < 26 + 40 + 8,
    "an OAuth token is shorter than a personal access token"
);

/// The panel's authorization server, over the store that [`Panel::oauth_store`](crate::Panel::oauth_store)
/// chose: it resolves clients, keeps the users' consents, issues codes and tokens, and authenticates
/// the access token that a request to the MCP server carries.
pub struct OAuth<U> {
    store: Arc<dyn UserOAuthStore<U>>,
    identities: EnterpriseIdentities<U>,
}

impl<U> Clone for OAuth<U> {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
            identities: self.identities.clone(),
        }
    }
}

impl<U> fmt::Debug for OAuth<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OAuth").finish_non_exhaustive()
    }
}

/// A token endpoint's answer (RFC 6749, section 5.1), sent with `Cache-Control: no-store`.
#[derive(Serialize)]
pub struct TokenResponse {
    access_token: String,
    token_type: &'static str,
    expires_in: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
    scope: String,
}

impl fmt::Debug for TokenResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenResponse")
            .field("expires_in", &self.expires_in)
            .field("scope", &self.scope)
            .finish_non_exhaustive()
    }
}

impl IntoResponse for TokenResponse {
    fn into_response(self) -> Response {
        ([(header::CACHE_CONTROL, "no-store")], Json(self)).into_response()
    }
}

/// An error of the token, revocation or registration endpoint (RFC 6749, section 5.2): a JSON
/// `{ error, error_description }`, `401` for a client that can't be authenticated and `400`
/// otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OAuthError {
    /// The error code, such as `invalid_grant`.
    pub error: &'static str,
    /// What went wrong, for the client's developer.
    pub description: String,
}

impl OAuthError {
    /// An error with the code `error`, such as `invalid_grant`.
    pub fn new(error: &'static str, description: impl Into<String>) -> Self {
        Self {
            error,
            description: description.into(),
        }
    }

    /// A request that misses a parameter, repeats one or is malformed.
    pub fn invalid_request(description: impl Into<String>) -> Self {
        Self::new("invalid_request", description)
    }

    /// An unknown client, or one that the request can't authenticate.
    pub fn invalid_client(description: impl Into<String>) -> Self {
        Self::new("invalid_client", description)
    }

    /// A code, refresh token or assertion that is invalid, expired, revoked or another client's.
    pub fn invalid_grant(description: impl Into<String>) -> Self {
        Self::new("invalid_grant", description)
    }

    fn status(&self) -> StatusCode {
        match self.error {
            "invalid_client" => StatusCode::UNAUTHORIZED,
            "temporarily_unavailable" => StatusCode::SERVICE_UNAVAILABLE,
            _ => StatusCode::BAD_REQUEST,
        }
    }
}

impl fmt::Display for OAuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.error, self.description)
    }
}

impl IntoResponse for OAuthError {
    fn into_response(self) -> Response {
        let status = self.status();
        let body = serde_json::json!({ "error": self.error, "error_description": self.description });
        (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
    }
}

impl<U> OAuth<U> {
    /// Deletes the codes and tokens that expired or were revoked more than a day ago, as
    /// `halogen:prune` does, and returns how many.
    ///
    /// # Errors
    ///
    /// Fails when they can't be deleted.
    pub async fn prune(&self) -> laravel::Result<u64> {
        let before = laravel::now()
            .checked_sub(1.day())
            .map_err(|error| laravel::Error::msg(format!("a day before now: {error}")))?;
        self.store.prune(before.timestamp()).await
    }
}

impl<U: Authenticatable> OAuth<U> {
    /// The server over the store that the host type `S` implements, which links an identity
    /// provider's users to the panel's too.
    pub fn of<S: OAuthStore<U> + EnterpriseIdentityStore<U>>() -> Self {
        Self {
            store: Arc::new(Store::<S, U>(std::marker::PhantomData)),
            identities: EnterpriseIdentities::of::<S>(),
        }
    }

    /// The links between an identity provider's users and the panel's, which an identity
    /// provider's grant finds its user through.
    pub(crate) fn identities(&self) -> &EnterpriseIdentities<U> {
        &self.identities
    }

    /// The clients that `user` let act as them, the newest first, with what each may do.
    ///
    /// # Errors
    ///
    /// Fails when the consents can't be read.
    pub async fn connected_clients(&self, user: &U) -> laravel::Result<Vec<ConnectedClient>> {
        self.store.consents(user).await
    }

    /// Revokes the access of the client whose row's ID is `client` to `user`'s account, on behalf of
    /// `actor`: the user, or an admin whom the policy lets revoke another user's AI access. The
    /// consent goes, and the client's tokens stop at their next request. Dispatches
    /// [`AiClientRevoked`].
    ///
    /// # Errors
    ///
    /// A `404` when the user never let the client in, or fails when it can't be written.
    pub async fn revoke_client(&self, actor: &U, user: &U, client: &str) -> laravel::Result<()> {
        let connected = self.store.consents(user).await?;
        let client_id = connected
            .iter()
            .find(|connected| connected.client.id == client)
            .map(|connected| connected.client.client_id.clone())
            .ok_or_else(|| laravel::abort(404))?;
        self.store.revoke_consent(user, client).await?;
        events::dispatch_security(AiClientRevoked {
            panel: panel(),
            actor: serde_json::to_value(actor.auth_id())?,
            user: serde_json::to_value(user.auth_id())?,
            client: client_id,
        })
        .await;
        Ok(())
    }

    /// The user and the token that `bearer`, an OAuth access token, authenticates: an active token,
    /// found by its hash. The caller checks its audience. None for an unknown, expired or revoked
    /// token, or one that can't be an access token.
    ///
    /// # Errors
    ///
    /// Fails when the token can't be read.
    pub async fn authenticate(&self, bearer: &str) -> laravel::Result<Option<(U, OAuthToken)>> {
        if bearer.len() != SECRET_LENGTH || !bearer.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return Ok(None);
        }
        let now = laravel::now().timestamp();
        Ok(self
            .store
            .find_token(&hash(bearer))
            .await?
            .filter(|credential| credential.token.is_active(now))
            .map(|credential| (credential.user, credential.token)))
    }

    /// Issues an access token of `user` to `client` for `grant`, bound to `resource`, with a refresh
    /// token unless `without_refresh_token`. It neither keeps nor checks a consent: the caller, such
    /// as a test, answers for the connection.
    ///
    /// # Errors
    ///
    /// Fails when the token can't be stored.
    pub async fn issue(
        &self,
        user: &U,
        client: &OAuthClient,
        grant: Grant,
        resource: &str,
        without_refresh_token: bool,
    ) -> laravel::Result<TokenResponse> {
        let (row, response) = mint(client, grant, resource, without_refresh_token)?;
        self.store.create_token(user, row).await?;
        Ok(response)
    }

    /// Issues an access token of `user` to `client` for an identity provider's grant, without a
    /// refresh token, and keeps the connection that the account page lists, marked with `issuer`.
    /// A consent of the user's own to the client stays as it is.
    pub(crate) async fn issue_for_issuer(
        &self,
        user: &U,
        client: &OAuthClient,
        grant: Grant,
        issuer: &str,
        resource: &str,
    ) -> Result<TokenResponse, OAuthError> {
        let earlier = self.store.consent(user, &client.id).await.map_err(server_error)?;
        if earlier.is_none_or(|earlier| earlier.issuer.is_some()) {
            let consent = Consent {
                grant: grant.clone(),
                issuer: Some(issuer.to_owned()),
            };
            self.store
                .save_consent(user, &client.id, consent)
                .await
                .map_err(server_error)?;
        }
        let (row, response) = mint(client, grant, resource, true).map_err(server_error)?;
        let token = self.store.create_token(user, row).await.map_err(server_error)?;
        self.held(user, client, &token, response).await
    }

    /// `response`, the answer that issued `token`, once the token is stored: when the consent that
    /// it stands on is gone, revoked while the token was issued, the token is revoked too.
    async fn held(
        &self,
        user: &U,
        client: &OAuthClient,
        token: &OAuthToken,
        response: TokenResponse,
    ) -> Result<TokenResponse, OAuthError> {
        if self
            .store
            .consent(user, &client.id)
            .await
            .map_err(server_error)?
            .is_some()
        {
            return Ok(response);
        }
        self.store.revoke_token(&token.id).await.map_err(server_error)?;
        Err(OAuthError::invalid_grant("the user revoked the client's access"))
    }

    /// The client whose `client_id` a request sends: one known by its metadata document, which the
    /// server fetches and keeps up to date, or with dynamic registration on, one that registered.
    pub(crate) async fn client(&self, mcp: &Mcp, client_id: &str) -> Result<OAuthClient, OAuthError> {
        if client_metadata::is_client_id_url(client_id) {
            let document = client_metadata::client_metadata(client_id)
                .await
                .map_err(|error| match error {
                    ClientMetadataError::Invalid(reason) => {
                        OAuthError::invalid_client(format!("the client's metadata document: {reason}"))
                    }
                    ClientMetadataError::Unavailable(reason) => OAuthError::new(
                        "temporarily_unavailable",
                        format!("the client's metadata document: {reason}"),
                    ),
                })?;
            let row = OAuthClientRow {
                client_id: client_id.to_owned(),
                name: document.client_name.unwrap_or_else(|| host_of(client_id)),
                client_uri: document.client_uri,
                logo_uri: document.logo_uri,
                redirect_uris: document.redirect_uris,
                is_registered: false,
            };
            return self.store.save_client(row).await.map_err(server_error);
        }
        match self.store.client(client_id).await.map_err(server_error)? {
            Some(client) if client.is_registered && mcp.has_dynamic_client_registration => Ok(client),
            _ => Err(OAuthError::invalid_client("the client is unknown")),
        }
    }

    /// The client known by `client_id` from an earlier request, as the token endpoint reads it.
    pub(crate) async fn known_client(&self, mcp: &Mcp, client_id: &str) -> Result<OAuthClient, OAuthError> {
        match self.store.client(client_id).await.map_err(server_error)? {
            Some(client) if !client.is_registered || mcp.has_dynamic_client_registration => Ok(client),
            _ => Err(OAuthError::invalid_client("the client is unknown")),
        }
    }

    /// Registers a client (RFC 7591), with an ID of its own.
    pub(crate) async fn register(&self, mut row: OAuthClientRow) -> laravel::Result<OAuthClient> {
        row.client_id = format!("halogen-client-{}", laravel::str::random(32).to_ascii_lowercase());
        row.is_registered = true;
        self.store.save_client(row).await
    }

    /// What `user` let the client do before on the consent page, if they let it in. An identity
    /// provider's grant is no consent of the user's, who still sees the page.
    pub(crate) async fn consent(&self, user: &U, client: &OAuthClient) -> laravel::Result<Option<Grant>> {
        let consent = self.store.consent(user, &client.id).await?;
        Ok(consent
            .filter(|consent| consent.issuer.is_none())
            .map(|consent| consent.grant))
    }

    /// Keeps `grant` among what `user` lets the client do, beside what they let it do before, and
    /// dispatches [`AiClientAuthorized`] for a first consent or [`AiScopeElevated`] for the scopes
    /// that a step-up adds. The user's consent takes the place of an identity provider's grant.
    pub(crate) async fn allow(&self, user: &U, client: &OAuthClient, grant: &Grant) -> laravel::Result<()> {
        let earlier = self.consent(user, client).await?;
        let actor = serde_json::to_value(user.auth_id())?;
        let own = |grant: Grant| Consent { grant, issuer: None };
        match earlier {
            None => {
                self.store.save_consent(user, &client.id, own(grant.clone())).await?;
                events::dispatch_security(AiClientAuthorized {
                    panel: panel(),
                    actor,
                    client: client.client_id.clone(),
                    grant: grant.clone(),
                    issuer: None,
                })
                .await;
            }
            Some(earlier) => {
                let added: Grant = grant
                    .scopes()
                    .filter(|scope| !Grant::from_iter([(*scope).clone()]).is_within(&earlier))
                    .cloned()
                    .collect();
                if added.is_empty() {
                    return Ok(());
                }
                let merged: Grant = earlier.scopes().chain(added.scopes()).cloned().collect();
                self.store.save_consent(user, &client.id, own(merged)).await?;
                events::dispatch_security(AiScopeElevated {
                    panel: panel(),
                    actor,
                    client: client.client_id.clone(),
                    added,
                })
                .await;
            }
        }
        Ok(())
    }

    /// Issues a code of `user` for the pending request, which the client exchanges once within
    /// five minutes.
    pub(crate) async fn issue_code(
        &self,
        user: &U,
        pending: &PendingAuthorization,
        grant: Grant,
    ) -> laravel::Result<String> {
        let code = laravel::str::random(SECRET_LENGTH);
        let row = AuthorizationCodeRow {
            code_hash: hash(&code),
            client: pending.client.clone(),
            redirect_uri: pending.redirect_uri.clone(),
            code_challenge: pending.code_challenge.clone(),
            grant,
            resource: pending.resource.clone(),
            expires_at: laravel::now().timestamp() + CODE_LIFETIME,
        };
        self.store.create_code(user, row).await?;
        Ok(code)
    }

    /// Exchanges an authorization code (RFC 6749, section 4.1.3, with PKCE): the code, taken once,
    /// must be the client's, unexpired, for the same redirect URI and resource, and its challenge
    /// the `S256` of `verifier`.
    pub(crate) async fn exchange_code(
        &self,
        client: &OAuthClient,
        code: &str,
        redirect_uri: &str,
        verifier: &str,
        resource: &str,
    ) -> Result<TokenResponse, OAuthError> {
        let Some(AuthorizationCode { user, row }) = self.store.take_code(&hash(code)).await.map_err(server_error)?
        else {
            return Err(OAuthError::invalid_grant("the code is invalid or was used"));
        };
        if row.client != client.id {
            return Err(OAuthError::invalid_grant("the code was issued to another client"));
        }
        if row.expires_at <= laravel::now().timestamp() {
            return Err(OAuthError::invalid_grant("the code expired"));
        }
        if row.redirect_uri != redirect_uri {
            return Err(OAuthError::invalid_grant(
                "the redirect URI isn't the authorization request's",
            ));
        }
        if !authorization::verifies(&row.code_challenge, verifier) {
            return Err(OAuthError::invalid_grant(
                "the code verifier doesn't match the code challenge",
            ));
        }
        if row.resource != resource {
            return Err(OAuthError::new(
                "invalid_target",
                "the resource isn't the authorization request's",
            ));
        }
        let (row, response) = mint(client, row.grant, resource, false).map_err(server_error)?;
        let token = self.store.create_token(&user, row).await.map_err(server_error)?;
        self.held(&user, client, &token, response).await
    }

    /// Exchanges a refresh token (RFC 6749, section 6), which rotates: the old one stops, and a
    /// refresh token used again revokes every token of the client for its user, as OAuth 2.1 asks of
    /// a public client. `scope`, when given, narrows the grant and never widens it.
    pub(crate) async fn refresh(
        &self,
        client: &OAuthClient,
        refresh_token: &str,
        scope: Option<Grant>,
        resource: &str,
    ) -> Result<TokenResponse, OAuthError> {
        let Some(OAuthCredential { user, token }) = self
            .store
            .find_refresh_token(&hash(refresh_token))
            .await
            .map_err(server_error)?
        else {
            return Err(OAuthError::invalid_grant("the refresh token is invalid"));
        };
        if token.client != client.id {
            return Err(OAuthError::invalid_grant(
                "the refresh token was issued to another client",
            ));
        }
        if token.revoked_at.is_some() {
            self.store
                .revoke_tokens(&user, &client.id)
                .await
                .map_err(server_error)?;
            return Err(OAuthError::invalid_grant("the refresh token was used already"));
        }
        if !token.is_refreshable(laravel::now().timestamp()) {
            return Err(OAuthError::invalid_grant("the refresh token expired"));
        }
        if token.resource != resource {
            return Err(OAuthError::new(
                "invalid_target",
                "the resource isn't the refresh token's",
            ));
        }
        let grant = match scope {
            Some(scope) if !scope.is_within(&token.grant) => {
                return Err(OAuthError::new("invalid_scope", "a refresh can't widen the grant"));
            }
            Some(scope) if !scope.is_empty() => scope,
            _ => token.grant.clone(),
        };
        let (row, response) = mint(client, grant, resource, false).map_err(server_error)?;
        let Some(rotated) = self
            .store
            .rotate_token(&token.id, &user, row)
            .await
            .map_err(server_error)?
        else {
            // Another request rotated it first, so one of the two replays it.
            self.store
                .revoke_tokens(&user, &client.id)
                .await
                .map_err(server_error)?;
            return Err(OAuthError::invalid_grant("the refresh token was used already"));
        };
        self.held(&user, client, &rotated, response).await
    }

    /// Revokes the access or refresh token `token` of `client` (RFC 7009). An unknown token, or
    /// another client's, changes nothing, as the RFC has the endpoint answer `200` either way.
    pub(crate) async fn revoke(&self, client: &OAuthClient, token: &str) -> laravel::Result<()> {
        let hashed = hash(token);
        let found = match self.store.find_token(&hashed).await? {
            Some(credential) => Some(credential),
            None => self.store.find_refresh_token(&hashed).await?,
        };
        if let Some(credential) = found.filter(|credential| credential.token.client == client.id) {
            self.store.revoke_token(&credential.token.id).await?;
        }
        Ok(())
    }
}

/// A new token of `client` for `grant`, bound to `resource`: its row to store, which holds its
/// secrets' hashes alone, and the answer that hands the client the secrets, with a refresh token
/// unless `without_refresh_token`.
fn mint(
    client: &OAuthClient,
    grant: Grant,
    resource: &str,
    without_refresh_token: bool,
) -> laravel::Result<(OAuthTokenRow, TokenResponse)> {
    let now = laravel::now();
    let access_token = laravel::str::random(SECRET_LENGTH);
    let refresh_token = (!without_refresh_token).then(|| laravel::str::random(SECRET_LENGTH));
    let refresh_expires_at = match refresh_token {
        Some(_) => Some(
            now.checked_add(REFRESH_TOKEN_DAYS.days())
                .map_err(|error| laravel::Error::msg(format!("a refresh token's expiry: {error}")))?
                .timestamp(),
        ),
        None => None,
    };
    let scope = grant.to_string();
    let row = OAuthTokenRow {
        client: client.id.clone(),
        token_hash: hash(&access_token),
        refresh_token_hash: refresh_token.as_deref().map(hash),
        grant,
        resource: resource.to_owned(),
        expires_at: now.timestamp() + ACCESS_TOKEN_LIFETIME,
        refresh_expires_at,
    };
    let response = TokenResponse {
        access_token,
        token_type: "Bearer",
        expires_in: ACCESS_TOKEN_LIFETIME.as_secs(),
        refresh_token,
        scope,
    };
    Ok((row, response))
}

/// The path of the panel that the request is for, which the security events carry.
fn panel() -> String {
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden::<String>(events::PANEL))
        .unwrap_or_default()
}

/// The host of an absolute URL, such as `claude.ai` of `https://claude.ai/oauth/metadata.json`, in
/// lowercase and without its port, or empty for a string that isn't one.
pub(crate) fn host_of(url: &str) -> String {
    let Some((_, rest)) = url.split_once("://") else {
        return String::new();
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let host = match host.strip_prefix('[') {
        Some(ipv6) => ipv6.split_once(']').map_or(host, |(address, _)| address),
        None => host.split(':').next().unwrap_or_default(),
    };
    host.to_ascii_lowercase()
}

/// An error that the server can't blame on the request, which it reports.
fn server_error(error: laravel::Error) -> OAuthError {
    laravel::report(error);
    OAuthError::new("server_error", "the authorization server failed")
}

/// The SHA-256 of a code or token, in lowercase hex, as its table holds it.
fn hash(secret: &str) -> String {
    hex::encode(Sha256::digest(secret.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_error_is_json_with_its_status() {
        assert_eq!(OAuthError::invalid_client("unknown").status(), StatusCode::UNAUTHORIZED);
        assert_eq!(OAuthError::invalid_grant("used").status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            OAuthError::new("temporarily_unavailable", "the document").status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(OAuthError::invalid_grant("used").to_string(), "invalid_grant: used");
    }

    #[test]
    fn secrets_are_stored_as_their_sha256() {
        assert_eq!(
            hash("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn the_host_of_a_client_s_url() {
        assert_eq!(host_of("https://claude.ai/oauth/client.json"), "claude.ai");
        assert_eq!(host_of("http://127.0.0.1:3000/callback"), "127.0.0.1");
        assert_eq!(host_of("https://user@Claude.AI:443"), "claude.ai");
        assert_eq!(host_of("http://[::1]:3000/callback"), "::1");
        assert_eq!(host_of("not a url"), "");
    }
}
