//! The panel's OAuth 2.1 authorization server, as MCP's authorization spec profiles it, which
//! [`Panel::oauth`](crate::Panel::oauth) turns on: how MCP hosts such as Claude and ChatGPT, and
//! the scripts of the HTTP API, connect as a user, with the user's consent and revocation per
//! client and server.
//!
//! - **Grants:** the authorization code with PKCE (`S256`) alone, the refresh token, which rotates on
//!   every use, and the JWT bearer grant of an organization's identity provider. No implicit or
//!   password grant, and no `offline_access`.
//! - **Clients:** a client's `client_id` is the HTTPS URL of its Client ID Metadata Document, which
//!   the server fetches, and with
//!   [`Panel::dynamic_client_registration`](crate::Panel::dynamic_client_registration) a client may
//!   register itself (RFC 7591) instead. Every client is public, and a redirect URI matches exactly.
//! - **Tokens:** opaque, stored as their SHA-256 alone, so that the resource server finds one with a
//!   single lookup and a revocation holds at the next call. An access token lives an hour and is
//!   bound to the URL that its request names, the RFC 8707 `resource`: the panel's MCP server or its
//!   HTTP API, at the panel's URL or under one of the user's tenants.
//! - **Consent:** the panel's consent page, where the user may untick scopes and narrow them to some
//!   resources and tenants. A consent is kept per user, client and server, so a client asks again
//!   only for a scope or a server that it didn't have, and the account page revokes the client at
//!   every server, with its tokens. An identity provider's grant keeps a consent marked with its
//!   issuer, which the account page lists and revokes alike.
//! - **Revocations hold:** every token stands on a consent. A token is stored first and then checked
//!   against its consent, which a revocation deletes before it revokes the tokens, and a refresh
//!   token rotates in one transaction, so that no token issued while a user revokes a client, or
//!   while a replayed refresh token revokes the client's tokens, stays active.
//!
//! The server stands on laravel-rust's public API until the framework ships its own (U37), when the
//! panel moves to it and this module goes.

mod authorization;
mod client_metadata;
pub mod enterprise;
mod metadata;
pub(crate) mod servers;
pub(crate) mod sites;
pub(crate) mod store;

use std::fmt;
use std::sync::{Arc, OnceLock};

use laravel::auth::Authenticatable;
use laravel::http::{StatusCode, header};
use laravel::prelude::*;
use laravel::time::{SignedDuration, ToSpan};
use serde::Serialize;

pub(crate) use authorization::{
    AuthorizationError, AuthorizationRequest, MALFORMED, PendingAuthorization, redirect_with,
};
pub(crate) use metadata::{authorization_server_metadata, protected_resource_metadata};
pub use store::{
    AuthorizationCode, AuthorizationCodeRow, ConnectedClient, Consent, OauthClient, OauthClientRow, OauthCredential,
    OauthToken, OauthTokenRow,
};

use self::client_metadata::ClientMetadataError;
use self::enterprise::EnterpriseIdentities;
use self::servers::ServerUrls;
use self::sites::Place;
use self::store::{EnterpriseIdentityStore, OauthStore, Store, UserOauthStore};
use super::Grant;
use crate::events::{self, AiClientAuthorized, AiClientRevoked, AiScopeElevated};
use crate::hash::sha256_hex;
use crate::panel::AnyPanel;

/// How long an access token works: an hour, after which the client refreshes it.
pub const ACCESS_TOKEN_LIFETIME: SignedDuration = SignedDuration::from_hours(1);

const REFRESH_TOKEN_DAYS: i64 = 30;

const CODE_LIFETIME: SignedDuration = SignedDuration::from_mins(5);

// A token is shorter than a personal access token, so that the resource server tells them apart by length.
const SECRET_LENGTH: usize = 64;

const _: () = assert!(
    SECRET_LENGTH < 26 + 40 + 8,
    "an OAuth token is shorter than a personal access token"
);

/// The panel's authorization server, over the store that [`Panel::oauth`](crate::Panel::oauth)
/// chose: it resolves clients, keeps the users' consents, issues codes and tokens, and authenticates
/// the access token that a request to the MCP server carries.
pub struct Oauth<U> {
    store: Arc<dyn UserOauthStore<U>>,
    identities: EnterpriseIdentities<U>,
    place: Arc<OnceLock<Place>>,
}

impl<U> Clone for Oauth<U> {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
            identities: self.identities.clone(),
            place: Arc::clone(&self.place),
        }
    }
}

impl<U> fmt::Debug for Oauth<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Oauth").finish_non_exhaustive()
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
#[non_exhaustive]
pub struct OauthError {
    /// The error code, such as `invalid_grant`.
    pub error: &'static str,
    /// What went wrong, for the client's developer.
    pub description: String,
}

impl OauthError {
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

impl fmt::Display for OauthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.error, self.description)
    }
}

impl IntoResponse for OauthError {
    fn into_response(self) -> Response {
        let status = self.status();
        let body = serde_json::json!({ "error": self.error, "error_description": self.description });
        (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
    }
}

impl<U> Oauth<U> {
    pub(crate) async fn forget_user(&self, user: &serde_json::Value) -> laravel::Result<Option<u64>> {
        self.store.forget_user(user).await
    }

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

impl<U: Authenticatable> Oauth<U> {
    /// The server over the store that the host type `S` implements, which links an identity
    /// provider's users to the panel's too.
    pub fn of<S: OauthStore<U> + EnterpriseIdentityStore<U>>() -> Self {
        Self {
            store: Arc::new(Store::<S, U>(std::marker::PhantomData)),
            identities: EnterpriseIdentities::of::<S>(),
            place: Arc::default(),
        }
    }

    pub(crate) fn is_at(&self, place: Place) {
        // Set once, by the application that mounts the panel.
        let _ = self.place.set(place);
    }

    // Whether another panel, which may keep its rows in the same tables, serves the URL `resource`. A server that host
    // code makes with `of` is no panel's, and reads and revokes every panel's.
    fn is_elsewhere(&self, resource: &str) -> bool {
        self.place.get().is_some_and(|place| place.is_elsewhere(resource))
    }

    async fn revoke_tokens(&self, user: &U, client: &str) -> laravel::Result<()> {
        self.store
            .revoke_tokens(user, client, &|resource| !self.is_elsewhere(resource))
            .await
    }

    pub(crate) fn identities(&self) -> &EnterpriseIdentities<U> {
        &self.identities
    }

    /// The clients that `user` let act as them, the newest first, with what each may do. A panel's own
    /// server lists those of that panel, and one made with [`of`](Self::of) those of every panel.
    ///
    /// # Errors
    ///
    /// Fails when the consents can't be read.
    pub async fn connected_clients(&self, user: &U) -> laravel::Result<Vec<ConnectedClient>> {
        let mut connected = self.store.consents(user).await?;
        connected.retain(|connected| !self.is_elsewhere(&connected.resource));
        Ok(connected)
    }

    /// Revokes the access of the client whose row's ID is `client` to `user`'s account, on behalf of
    /// `actor`: the user, or an admin whom the policy lets revoke another user's AI access. The
    /// consent goes, and the client's tokens stop at their next request, at the panels whose clients
    /// [`connected_clients`](Self::connected_clients) lists. Dispatches [`AiClientRevoked`].
    ///
    /// # Errors
    ///
    /// A `404` when the user never let the client in, or fails when it can't be written.
    pub async fn revoke_client(&self, actor: &U, user: &U, client: &str) -> laravel::Result<()> {
        let connected = self.connected_clients(user).await?;
        let revoked = connected
            .into_iter()
            .map(|connected| connected.client)
            .find(|connected| connected.id == client)
            .ok_or_else(|| laravel::abort(404))?;
        self.store
            .revoke_consent(user, client, &|resource| !self.is_elsewhere(resource))
            .await?;
        events::dispatch_security(AiClientRevoked {
            panel: panel(),
            actor: serde_json::to_value(actor.auth_id())?,
            user: serde_json::to_value(user.auth_id())?,
            client: revoked.client_id,
            name: revoked.name,
            ip: events::current_ip(),
        })
        .await;
        Ok(())
    }

    // Those that `user` let in at `panel`, whose server this is, and whether there were any.
    pub(crate) async fn revoke_clients(&self, panel: &AnyPanel<U>, user: &U) -> laravel::Result<bool> {
        let key = serde_json::to_value(user.auth_id())?;
        let mut revoked = Vec::new();
        for connected in self.connected_clients(user).await? {
            let OauthClient {
                id, client_id, name, ..
            } = connected.client;
            // A client connected to both servers has a consent at each, which one revocation ends.
            if revoked.contains(&id) {
                continue;
            }
            self.store
                .revoke_consent(user, &id, &|resource| !self.is_elsewhere(resource))
                .await?;
            events::dispatch_security(AiClientRevoked {
                panel: panel.path.to_string(),
                actor: key.clone(),
                user: key.clone(),
                client: client_id,
                name,
                ip: events::current_ip(),
            })
            .await;
            revoked.push(id);
        }
        Ok(!revoked.is_empty())
    }

    /// The user and the token that `bearer`, an OAuth access token, authenticates: an active token,
    /// found by its hash. The caller checks its audience. None for an unknown, expired or revoked
    /// token, or one that can't be an access token.
    ///
    /// # Errors
    ///
    /// Fails when the token can't be read.
    pub async fn authenticate(&self, bearer: &str) -> laravel::Result<Option<(U, OauthToken)>> {
        if bearer.len() != SECRET_LENGTH || !bearer.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return Ok(None);
        }
        let now = laravel::now().timestamp();
        Ok(self
            .store
            .find_token(&sha256_hex(bearer))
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
        client: &OauthClient,
        grant: Grant,
        resource: &str,
        without_refresh_token: bool,
    ) -> laravel::Result<TokenResponse> {
        let (row, response) = mint(client, grant, resource, without_refresh_token)?;
        self.store.create_token(user, row).await?;
        Ok(response)
    }

    // An identity provider's grant is for the MCP server at the panel's URL, `resource`, which is also its consent's
    // server.
    pub(crate) async fn issue_for_issuer(
        &self,
        user: &U,
        client: &OauthClient,
        grant: Grant,
        issuer: &str,
        resource: &str,
    ) -> Result<TokenResponse, OauthError> {
        let earlier = self
            .store
            .consent(user, &client.id, resource)
            .await
            .map_err(server_error)?;
        let grant = match earlier {
            // The tenants that the user limited the client to hold, whoever grants it access.
            Some(Consent {
                grant: own,
                issuer: None,
                ..
            }) => grant.where_allowed(&own),
            _ => {
                let consent = Consent {
                    resource: resource.to_owned(),
                    grant: grant.clone(),
                    issuer: Some(issuer.to_owned()),
                };
                self.store
                    .save_consent(user, &client.id, consent)
                    .await
                    .map_err(server_error)?;
                grant
            }
        };
        let (row, response) = mint(client, grant, resource, true).map_err(server_error)?;
        let token = self.store.create_token(user, row).await.map_err(server_error)?;
        // The provider may grant scopes that the user's own consent lacks.
        self.held(user, client, resource, &token, response, Grant::reaches_no_further)
            .await
    }

    // A token stands on the consent to its server, `server`'s URL, whichever of the server's URLs the token works at, as
    // long as its grant `fits` the consent's.
    async fn held(
        &self,
        user: &U,
        client: &OauthClient,
        server: &str,
        token: &OauthToken,
        response: TokenResponse,
        fits: fn(&Grant, &Grant) -> bool,
    ) -> Result<TokenResponse, OauthError> {
        let consent = self
            .store
            .consent(user, &client.id, server)
            .await
            .map_err(server_error)?;
        if consent.is_some_and(|consent| fits(&token.grant, &consent.grant)) {
            return Ok(response);
        }
        self.store.revoke_token(&token.id).await.map_err(server_error)?;
        Err(OauthError::invalid_grant(
            "the user revoked the client's access or limited it further",
        ))
    }

    pub(crate) async fn client(&self, has_registration: bool, client_id: &str) -> Result<OauthClient, OauthError> {
        if client_metadata::is_client_id_url(client_id) {
            let document = client_metadata::client_metadata(client_id)
                .await
                .map_err(|error| match error {
                    ClientMetadataError::Invalid(reason) => {
                        OauthError::invalid_client(format!("the client's metadata document: {reason}"))
                    }
                    ClientMetadataError::Unavailable(reason) => OauthError::new(
                        "temporarily_unavailable",
                        format!("the client's metadata document: {reason}"),
                    ),
                })?;
            let row = OauthClientRow {
                client_id: client_id.to_owned(),
                name: document.client_name.unwrap_or_else(|| host_of(client_id)),
                client_uri: https_only(document.client_uri),
                logo_uri: https_only(document.logo_uri),
                redirect_uris: document.redirect_uris,
                is_registered: false,
            };
            return self.store.save_client(row).await.map_err(server_error);
        }
        match self.store.client(client_id).await.map_err(server_error)? {
            Some(client) if client.is_registered && has_registration => Ok(client),
            _ => Err(OauthError::invalid_client("the client is unknown")),
        }
    }

    pub(crate) async fn known_client(
        &self,
        has_registration: bool,
        client_id: &str,
    ) -> Result<OauthClient, OauthError> {
        match self.store.client(client_id).await.map_err(server_error)? {
            Some(client) if !client.is_registered || has_registration => Ok(client),
            _ => Err(OauthError::invalid_client("the client is unknown")),
        }
    }

    pub(crate) async fn register(&self, mut row: OauthClientRow) -> laravel::Result<OauthClient> {
        row.client_id = format!("halogen-client-{}", laravel::str::random(32).to_ascii_lowercase());
        row.is_registered = true;
        self.store.save_client(row).await
    }

    // The user's own consent to the client at the server whose URL is `server`. An identity provider's grant is no
    // consent of the user's, who still sees the page.
    pub(crate) async fn consent(&self, user: &U, client: &OauthClient, server: &str) -> laravel::Result<Option<Grant>> {
        let consent = self.store.consent(user, &client.id, server).await?;
        Ok(consent
            .filter(|consent| consent.issuer.is_none())
            .map(|consent| consent.grant))
    }

    // The user's own consents to the client, at each of the panel's servers.
    pub(crate) async fn granted(&self, user: &U, client: &OauthClient) -> laravel::Result<Vec<Grant>> {
        Ok(self
            .connected_clients(user)
            .await?
            .into_iter()
            .filter(|connected| connected.client.id == client.id && connected.issuer.is_none())
            .map(|connected| connected.grant)
            .collect())
    }

    pub(crate) async fn allow(
        &self,
        user: &U,
        client: &OauthClient,
        server: &str,
        grant: &Grant,
    ) -> laravel::Result<()> {
        let earlier = self.consent(user, client, server).await?;
        let actor = serde_json::to_value(user.auth_id())?;
        let own = |grant: Grant| Consent {
            resource: server.to_owned(),
            grant,
            issuer: None,
        };
        match earlier {
            None => {
                self.store.save_consent(user, &client.id, own(grant.clone())).await?;
                events::dispatch_security(AiClientAuthorized {
                    panel: panel(),
                    actor,
                    client: client.client_id.clone(),
                    grant: grant.clone(),
                    issuer: None,
                    name: client.name.clone(),
                    ip: events::current_ip(),
                })
                .await;
            }
            Some(earlier) => {
                let consent = grant.over(&earlier);
                if consent == earlier {
                    return Ok(());
                }
                let is_limited_further = !earlier.is_within(&consent);
                self.store.save_consent(user, &client.id, own(consent)).await?;
                // The tokens that the client holds already reach the tenants or hold the scopes that the consent just lost.
                if is_limited_further {
                    self.revoke_tokens(user, &client.id).await?;
                }
                let added = grant.beyond(&earlier);
                if !added.is_empty() {
                    events::dispatch_security(AiScopeElevated {
                        panel: panel(),
                        actor,
                        client: client.client_id.clone(),
                        added,
                        name: client.name.clone(),
                        ip: events::current_ip(),
                    })
                    .await;
                }
            }
        }
        Ok(())
    }

    // The consent that a token bound to `resource` stands on.
    fn consent_of<'a>(&self, servers: &'a ServerUrls, resource: &str) -> Result<&'a str, OauthError> {
        servers
            .of_resource(resource)
            .filter(|_| !self.is_elsewhere(resource))
            .ok_or_else(|| OauthError::new("invalid_target", "the resource is no server of the panel"))
    }

    pub(crate) async fn issue_code(
        &self,
        user: &U,
        pending: &PendingAuthorization,
        grant: Grant,
    ) -> laravel::Result<String> {
        let code = laravel::str::random(SECRET_LENGTH);
        let row = AuthorizationCodeRow {
            code_hash: sha256_hex(&code),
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

    // RFC 6749, section 4.1.3, with PKCE. The code is taken before its checks, so that a failed exchange spends it.
    pub(crate) async fn exchange_code(
        &self,
        client: &OauthClient,
        code: &str,
        redirect_uri: &str,
        verifier: &str,
        resource: &str,
        servers: &ServerUrls,
    ) -> Result<TokenResponse, OauthError> {
        let Some(AuthorizationCode { user, row }) =
            self.store.take_code(&sha256_hex(code)).await.map_err(server_error)?
        else {
            return Err(OauthError::invalid_grant("the code is invalid or was used"));
        };
        if row.client != client.id {
            return Err(OauthError::invalid_grant("the code was issued to another client"));
        }
        if row.expires_at <= laravel::now().timestamp() {
            return Err(OauthError::invalid_grant("the code expired"));
        }
        if row.redirect_uri != redirect_uri {
            return Err(OauthError::invalid_grant(
                "the redirect URI isn't the authorization request's",
            ));
        }
        if !authorization::verifies(&row.code_challenge, verifier) {
            return Err(OauthError::invalid_grant(
                "the code verifier doesn't match the code challenge",
            ));
        }
        if row.resource != resource {
            return Err(OauthError::new(
                "invalid_target",
                "the resource isn't the authorization request's",
            ));
        }
        let server = self.consent_of(servers, resource)?;
        let (row, response) = mint(client, row.grant, resource, false).map_err(server_error)?;
        let token = self.store.create_token(&user, row).await.map_err(server_error)?;
        self.held(&user, client, server, &token, response, Grant::is_within)
            .await
    }

    // RFC 6749, section 6. A refresh token used again revokes every token of the client for its user, as OAuth 2.1 asks
    // of a public client. The new token is bound to the refresh token's resource, which a request may name again.
    pub(crate) async fn refresh(
        &self,
        client: &OauthClient,
        refresh_token: &str,
        scope: Option<Grant>,
        asked: Option<&str>,
        servers: &ServerUrls,
    ) -> Result<TokenResponse, OauthError> {
        let Some(OauthCredential { user, token }) = self
            .store
            .find_refresh_token(&sha256_hex(refresh_token))
            .await
            .map_err(server_error)?
        else {
            return Err(OauthError::invalid_grant("the refresh token is invalid"));
        };
        if token.client != client.id {
            return Err(OauthError::invalid_grant(
                "the refresh token was issued to another client",
            ));
        }
        if self.is_elsewhere(&token.resource) {
            return Err(OauthError::invalid_grant(
                "the refresh token was issued by another panel",
            ));
        }
        if token.revoked_at.is_some() {
            self.revoke_tokens(&user, &client.id).await.map_err(server_error)?;
            return Err(OauthError::invalid_grant("the refresh token was used already"));
        }
        if !token.is_refreshable(laravel::now().timestamp()) {
            return Err(OauthError::invalid_grant("the refresh token expired"));
        }
        if asked.is_some_and(|asked| asked != token.resource) {
            return Err(OauthError::new(
                "invalid_target",
                "the resource isn't the refresh token's",
            ));
        }
        let resource = token.resource.as_str();
        let server = self.consent_of(servers, resource)?;
        let grant = match scope.map(|scope| scope.where_allowed(&token.grant)) {
            Some(scope) if !scope.is_within(&token.grant) => {
                return Err(OauthError::new("invalid_scope", "a refresh can't widen the grant"));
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
            self.revoke_tokens(&user, &client.id).await.map_err(server_error)?;
            return Err(OauthError::invalid_grant("the refresh token was used already"));
        };
        self.held(&user, client, server, &rotated, response, Grant::is_within)
            .await
    }

    // RFC 7009 has the endpoint answer `200` for an unknown token or another client's.
    pub(crate) async fn revoke(&self, client: &OauthClient, token: &str) -> laravel::Result<()> {
        let hashed = sha256_hex(token);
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

// The row holds the secrets' hashes alone.
fn mint(
    client: &OauthClient,
    grant: Grant,
    resource: &str,
    without_refresh_token: bool,
) -> laravel::Result<(OauthTokenRow, TokenResponse)> {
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
    let row = OauthTokenRow {
        client: client.id.clone(),
        token_hash: sha256_hex(&access_token),
        refresh_token_hash: refresh_token.as_deref().map(sha256_hex),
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

fn panel() -> String {
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden::<String>(events::PANEL))
        .unwrap_or_default()
}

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

// A client registers one to ten redirect URIs, by registration or by its metadata document.
const MAX_REDIRECT_URIS: usize = 10;

pub(crate) fn is_redirect_uri(uri: &str) -> bool {
    let host = host_of(uri);
    // A browser reads a backslash as a slash, and so another host than `host_of` does.
    !uri.contains(['#', '\\'])
        && !uri.chars().any(char::is_whitespace)
        && !host.is_empty()
        && match uri.split_once("://").map(|(scheme, _)| scheme) {
            Some("https") => true,
            Some("http") => matches!(host.as_str(), "127.0.0.1" | "::1" | "localhost"),
            _ => false,
        }
}

pub(crate) fn has_redirect_uris(uris: &[String]) -> bool {
    (1..=MAX_REDIRECT_URIS).contains(&uris.len()) && uris.iter().all(|uri| is_redirect_uri(uri))
}

// A client's links show on the consent page, so one that isn't HTTPS is dropped.
pub(crate) fn https_only(uri: Option<String>) -> Option<String> {
    uri.filter(|uri| uri.starts_with("https://"))
}

fn server_error(error: laravel::Error) -> OauthError {
    laravel::report(error);
    OauthError::new("server_error", "the authorization server failed")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_error_is_json_with_its_status() {
        assert_eq!(OauthError::invalid_client("unknown").status(), StatusCode::UNAUTHORIZED);
        assert_eq!(OauthError::invalid_grant("used").status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            OauthError::new("temporarily_unavailable", "the document").status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(OauthError::invalid_grant("used").to_string(), "invalid_grant: used");
    }

    #[test]
    fn secrets_are_stored_as_their_sha256() {
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn a_redirect_uri_is_https_or_on_the_loopback_address() {
        assert!(is_redirect_uri("https://chatgpt.com/connector_platform_oauth_redirect"));
        assert!(is_redirect_uri("http://127.0.0.1:3000/callback"));
        assert!(is_redirect_uri("http://localhost:6274/oauth/callback"));
        assert!(!is_redirect_uri("http://evil.test/callback"));
        assert!(!is_redirect_uri("https://claude.ai/callback#fragment"));
        assert!(!is_redirect_uri("javascript:alert(1)"));
        assert!(!is_redirect_uri("javascript://claude.ai/%0Aalert(1)"));
        assert!(!is_redirect_uri("/relative"));
        assert!(!is_redirect_uri("https://evil.test\\@claude.ai/callback"));
        assert!(!has_redirect_uris(&[]));
        assert!(!has_redirect_uris(&vec!["https://claude.ai/callback".to_owned(); 11]));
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
