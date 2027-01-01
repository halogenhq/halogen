use std::fmt;
use std::future::Future;
use std::marker::PhantomData;

use laravel::time::Timestamp;
use serde_json::Value;

use super::enterprise::EnterpriseIdentity;
use super::host_of;
use crate::ai::Grant;
use crate::resource::BoxFuture;

/// A client of the panel's authorization server: one whose `client_id` is the URL of its Client ID
/// Metadata Document, which the server fetched, or one that registered itself with Dynamic Client
/// Registration.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OauthClient {
    /// The row's ID, a ULID, which the consents and tokens name.
    pub id: String,
    /// The `client_id` that the client sends: its metadata document's HTTPS URL, or the ID that its
    /// registration gave it.
    pub client_id: String,
    /// The client's name, such as `Claude`.
    pub name: String,
    /// The client's home page.
    pub client_uri: Option<String>,
    /// The client's logo.
    pub logo_uri: Option<String>,
    /// The redirect URIs that the client may send a user back to, matched exactly.
    pub redirect_uris: Vec<String>,
    /// Whether the client registered itself, rather than being known by its metadata document.
    pub is_registered: bool,
}

impl OauthClient {
    /// The client whose row is `id`, known by its metadata document, which gives neither a home page nor a logo.
    pub fn new(
        id: impl Into<String>,
        client_id: impl Into<String>,
        name: impl Into<String>,
        redirect_uris: Vec<String>,
    ) -> Self {
        Self {
            id: id.into(),
            client_id: client_id.into(),
            name: name.into(),
            client_uri: None,
            logo_uri: None,
            redirect_uris,
            is_registered: false,
        }
    }

    // Where the user knows the client from, for a consent that goes to `redirect_uri`.
    pub(crate) fn host_at(&self, redirect_uri: &str) -> String {
        host_of(if self.is_registered {
            redirect_uri
        } else {
            &self.client_id
        })
    }

    // Every host that a registered client may send its user to, since the consent doesn't keep which one it was for.
    pub(crate) fn host(&self) -> String {
        if !self.is_registered {
            return host_of(&self.client_id);
        }
        let mut hosts: Vec<String> = Vec::new();
        for host in self.redirect_uris.iter().map(|uri| host_of(uri)) {
            if !host.is_empty() && !hosts.contains(&host) {
                hosts.push(host);
            }
        }
        hosts.join(", ")
    }
}

/// A client's row to store, which [`OauthStore::save_client`] inserts or updates by its
/// `client_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OauthClientRow {
    /// The `client_id` that the client sends.
    pub client_id: String,
    /// The client's name.
    pub name: String,
    /// The client's home page.
    pub client_uri: Option<String>,
    /// The client's logo.
    pub logo_uri: Option<String>,
    /// The redirect URIs that the client may use.
    pub redirect_uris: Vec<String>,
    /// Whether the client registered itself.
    pub is_registered: bool,
}

impl OauthClientRow {
    /// The row of a client known by its metadata document, which gives neither a home page nor a logo.
    pub fn new(client_id: impl Into<String>, name: impl Into<String>, redirect_uris: Vec<String>) -> Self {
        Self {
            client_id: client_id.into(),
            name: name.into(),
            client_uri: None,
            logo_uri: None,
            redirect_uris,
            is_registered: false,
        }
    }
}

/// What a user lets a client do as them at one of the panel's servers: the scopes that they allowed
/// on the consent page, or that their organization's identity provider granted the client for them.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Consent {
    /// The URL of the server that the consent is for: the panel's MCP server or its HTTP API, or
    /// one of them under a tenant.
    pub resource: String,
    /// What the client may do there.
    pub grant: Grant,
    /// The identity provider that granted it, for a connection that the organization manages, or
    /// none for the user's own consent.
    pub issuer: Option<String>,
}

impl Consent {
    /// A user's own consent to `grant` at the server `resource`.
    pub fn new(resource: impl Into<String>, grant: Grant) -> Self {
        Self {
            resource: resource.into(),
            grant,
            issuer: None,
        }
    }
}

/// A client connected to a user at one of the panel's servers, as the account page lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConnectedClient {
    /// The client.
    pub client: OauthClient,
    /// The URL of the server.
    pub resource: String,
    /// What the user, or their identity provider, let it do there.
    pub grant: Grant,
    /// The identity provider that granted it, for a connection that the organization manages.
    pub issuer: Option<String>,
    /// When the client was first connected to the server.
    pub connected_at: Timestamp,
}

impl ConnectedClient {
    /// `client`, connected to the server `resource` since `connected_at` by the user's own consent.
    pub fn new(client: OauthClient, resource: impl Into<String>, grant: Grant, connected_at: Timestamp) -> Self {
        Self {
            client,
            resource: resource.into(),
            grant,
            issuer: None,
            connected_at,
        }
    }
}

/// An authorization code's row to store, which only its hash identifies.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AuthorizationCodeRow {
    /// The SHA-256 of the code, in lowercase hex.
    pub code_hash: String,
    /// The ID of the client's row.
    pub client: String,
    /// The redirect URI of the authorization request, which the token request repeats.
    pub redirect_uri: String,
    /// The PKCE `S256` challenge, which the token request's verifier answers.
    pub code_challenge: String,
    /// What the user granted.
    pub grant: Grant,
    /// The URL of the server that the tokens are for.
    pub resource: String,
    /// When the code stops working.
    pub expires_at: Timestamp,
}

impl AuthorizationCodeRow {
    /// The row of the code whose hash is `code_hash`, for the client whose row is `client`.
    pub fn new(
        code_hash: impl Into<String>,
        client: impl Into<String>,
        redirect_uri: impl Into<String>,
        code_challenge: impl Into<String>,
        grant: Grant,
        resource: impl Into<String>,
        expires_at: Timestamp,
    ) -> Self {
        Self {
            code_hash: code_hash.into(),
            client: client.into(),
            redirect_uri: redirect_uri.into(),
            code_challenge: code_challenge.into(),
            grant,
            resource: resource.into(),
            expires_at,
        }
    }
}

/// An authorization code taken from its table, with its user.
#[non_exhaustive]
pub struct AuthorizationCode<U> {
    /// The user who granted it.
    pub user: U,
    /// The code's row.
    pub row: AuthorizationCodeRow,
}

impl<U> AuthorizationCode<U> {
    /// The code that `user` granted.
    pub const fn new(user: U, row: AuthorizationCodeRow) -> Self {
        Self { user, row }
    }
}

impl<U> fmt::Debug for AuthorizationCode<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthorizationCode")
            .field("client", &self.row.client)
            .field("grant", &self.row.grant)
            .finish_non_exhaustive()
    }
}

/// An OAuth access token's row to store, with its refresh token, each identified by its hash.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OauthTokenRow {
    /// The ID of the client's row.
    pub client: String,
    /// The SHA-256 of the access token, in lowercase hex.
    pub token_hash: String,
    /// The SHA-256 of the refresh token, when the grant issues one.
    pub refresh_token_hash: Option<String>,
    /// What the token lets the client do.
    pub grant: Grant,
    /// The token's audience: the panel's MCP URL.
    pub resource: String,
    /// When the access token stops working.
    pub expires_at: Timestamp,
    /// When the refresh token stops working.
    pub refresh_expires_at: Option<Timestamp>,
}

impl OauthTokenRow {
    /// The row of the access token whose hash is `token_hash`, without a refresh token.
    pub fn new(
        client: impl Into<String>,
        token_hash: impl Into<String>,
        grant: Grant,
        resource: impl Into<String>,
        expires_at: Timestamp,
    ) -> Self {
        Self {
            client: client.into(),
            token_hash: token_hash.into(),
            refresh_token_hash: None,
            grant,
            resource: resource.into(),
            expires_at,
            refresh_expires_at: None,
        }
    }
}

/// An OAuth access token as its table holds it, without its hashes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OauthToken {
    /// The row's ID, a ULID.
    pub id: String,
    /// The ID of the client's row.
    pub client: String,
    /// What the token lets the client do.
    pub grant: Grant,
    /// The token's audience.
    pub resource: String,
    /// When the access token stops working.
    pub expires_at: Timestamp,
    /// When the refresh token stops working, if the token has one.
    pub refresh_expires_at: Option<Timestamp>,
    /// When the token was revoked, by its client, its user or a rotation.
    pub revoked_at: Option<Timestamp>,
}

impl OauthToken {
    /// The token whose row is `id`, without a refresh token and not revoked.
    pub fn new(
        id: impl Into<String>,
        client: impl Into<String>,
        grant: Grant,
        resource: impl Into<String>,
        expires_at: Timestamp,
    ) -> Self {
        Self {
            id: id.into(),
            client: client.into(),
            grant,
            resource: resource.into(),
            expires_at,
            refresh_expires_at: None,
            revoked_at: None,
        }
    }

    /// Whether the access token authenticates requests at `now`.
    pub fn is_active(&self, now: Timestamp) -> bool {
        self.revoked_at.is_none() && self.expires_at > now
    }

    /// Whether the refresh token may be exchanged at `now`.
    pub fn is_refreshable(&self, now: Timestamp) -> bool {
        self.revoked_at.is_none() && self.refresh_expires_at.is_some_and(|expires_at| expires_at > now)
    }
}

/// A token found by one of its hashes, with its user.
#[non_exhaustive]
pub struct OauthCredential<U> {
    /// The token's user.
    pub user: U,
    /// The token.
    pub token: OauthToken,
}

impl<U> OauthCredential<U> {
    /// The credential of `user`.
    pub const fn new(user: U, token: OauthToken) -> Self {
        Self { user, token }
    }
}

impl<U> fmt::Debug for OauthCredential<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OauthCredential")
            .field("token", &self.token)
            .finish_non_exhaustive()
    }
}

/// The tables of the panel's OAuth 2.1 authorization server: its clients, the users' consents, the
/// authorization codes and the tokens, which `#[derive(halogen::OauthStore)]` implements on a
/// host type and `halogen:install --ai` writes with their migration. Every secret is stored as its
/// SHA-256 alone.
///
/// Each query of a user's consents filters by the user's key. When the framework ships an
/// authorization server, the panel moves to it, and this store goes.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the OAuth clients of a `{U}`",
    label = "derive `halogen::OauthStore` for this `#[model]`",
    note = "add `#[derive(halogen::OauthStore)]` and `#[oauth(user = {U})]` to `{Self}`, or run `halogen:install \
            --ai`, which writes the model and its migration"
)]
pub trait OauthStore<U>: Send + Sync + 'static {
    /// The client whose `client_id` is `client_id`.
    fn client(client_id: &str) -> impl Future<Output = laravel::Result<Option<OauthClient>>> + Send;

    /// Stores `row` as a client, or updates the client with its `client_id`, with a new ULID as the
    /// ID of a new one.
    fn save_client(row: OauthClientRow) -> impl Future<Output = laravel::Result<OauthClient>> + Send;

    /// What the user lets the client whose row's ID is `client` do at the server whose URL is
    /// `resource`, if they connected it there.
    fn consent(user: &U, client: &str, resource: &str)
    -> impl Future<Output = laravel::Result<Option<Consent>>> + Send;

    /// Keeps `consent` as what the user lets the client do at its server, in place of any earlier
    /// one there.
    fn save_consent(user: &U, client: &str, consent: Consent) -> impl Future<Output = laravel::Result<()>> + Send;

    /// The user's consents, one for each client and server, the newest first.
    fn consents(user: &U) -> impl Future<Output = laravel::Result<Vec<ConnectedClient>>> + Send;

    /// Forgets the user's consents to the client at every server, then revokes the client's tokens
    /// of the user. A `404` when the user has no consent to the client. The consents go first: a
    /// token issued meanwhile is then either among those revoked or finds no consent once stored,
    /// which revokes it.
    fn revoke_consent(user: &U, client: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Does what [`revoke_consent`](Self::revoke_consent) does for the consents, the tokens and the
    /// codes at the servers whose URLs `is_own` takes, since another panel may keep its rows in the
    /// same tables. `#[derive(halogen::OauthStore)]` implements it. A store that doesn't revokes the
    /// client at every panel.
    fn revoke_consent_at(
        user: &U,
        client: &str,
        is_own: &(dyn Fn(&str) -> bool + Sync),
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = is_own;
        Self::revoke_consent(user, client)
    }

    /// Stores an authorization code of `user`.
    fn create_code(user: &U, row: AuthorizationCodeRow) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Takes the code whose hash is `code_hash`, which deletes it, so that of two requests with one
    /// code one gets it. None when no row has the hash, or its user no longer exists.
    fn take_code(code_hash: &str) -> impl Future<Output = laravel::Result<Option<AuthorizationCode<U>>>> + Send;

    /// Stores a token of `user`.
    fn create_token(user: &U, row: OauthTokenRow) -> impl Future<Output = laravel::Result<OauthToken>> + Send;

    /// The token whose access token's hash is `token_hash`, with its user, revoked and expired ones
    /// included.
    fn find_token(token_hash: &str) -> impl Future<Output = laravel::Result<Option<OauthCredential<U>>>> + Send;

    /// The token whose refresh token's hash is `refresh_token_hash`, with its user, revoked and
    /// expired ones included.
    fn find_refresh_token(
        refresh_token_hash: &str,
    ) -> impl Future<Output = laravel::Result<Option<OauthCredential<U>>>> + Send;

    /// Revokes the token whose row's ID is `id`, and returns whether it was active.
    fn revoke_token(id: &str) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// Rotates a refresh token in one transaction: revokes the token whose row's ID is `id` and
    /// stores `row` as its replacement, of `user`. None, storing nothing, when the token was revoked
    /// already. Of two requests with one refresh token, one rotates it, and the other's revocation
    /// of the client's tokens, as a replay asks, always finds the replacement.
    fn rotate_token(
        id: &str,
        user: &U,
        row: OauthTokenRow,
    ) -> impl Future<Output = laravel::Result<Option<OauthToken>>> + Send;

    /// Revokes every token that the client whose row's ID is `client` holds of `user`, as a replayed
    /// refresh token asks.
    fn revoke_tokens(user: &U, client: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Does what [`revoke_tokens`](Self::revoke_tokens) does for the tokens of the servers whose
    /// URLs `is_own` takes, as [`revoke_consent_at`](Self::revoke_consent_at) does.
    fn revoke_tokens_at(
        user: &U,
        client: &str,
        is_own: &(dyn Fn(&str) -> bool + Sync),
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = is_own;
        Self::revoke_tokens(user, client)
    }

    /// Erases the user whose key is `user`, as JSON, from the table: it deletes their consents, codes, tokens
    /// and identities. It returns how many rows it deleted, or
    /// `None`, as its default does, when the store can't, which `halogen:forget-user` tells.
    fn forget_user(user: &Value) -> impl Future<Output = laravel::Result<Option<u64>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// Deletes the codes and tokens that expired or were revoked before `before`, and returns how
    /// many.
    fn prune(before: Timestamp) -> impl Future<Output = laravel::Result<u64>> + Send;
}

/// The links between the identity provider's users and the panel's, which `#[derive(halogen::OauthStore)]`
/// implements on the same host type as [`OauthStore`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the identities of a `{U}` at an identity provider",
    label = "derive `halogen::OauthStore` for this `#[model]`",
    note = "`#[derive(halogen::OauthStore)]` implements both `OauthStore` and `EnterpriseIdentityStore`"
)]
pub trait EnterpriseIdentityStore<U>: Send + Sync + 'static {
    /// The user whom `identity` is linked to.
    fn find(identity: &EnterpriseIdentity) -> impl Future<Output = laravel::Result<Option<U>>> + Send;

    /// The user whose email address is `email` and verified, the first time an identity signs in.
    fn find_verified(email: &str) -> impl Future<Output = laravel::Result<Option<U>>> + Send;

    /// Links `identity` to `user`, so that its later assertions find the user whatever their email.
    fn link(identity: &EnterpriseIdentity, user: &U) -> impl Future<Output = laravel::Result<()>> + Send;
}

type IsOwn<'a> = &'a (dyn Fn(&str) -> bool + Sync);

pub(crate) trait UserOauthStore<U>: Send + Sync {
    fn client<'a>(&self, client_id: &'a str) -> BoxFuture<'a, Option<OauthClient>>;
    fn save_client(&self, row: OauthClientRow) -> BoxFuture<'static, OauthClient>;
    fn consent<'a>(&self, user: &'a U, client: &'a str, resource: &'a str) -> BoxFuture<'a, Option<Consent>>;
    fn save_consent<'a>(&self, user: &'a U, client: &'a str, consent: Consent) -> BoxFuture<'a, ()>;
    fn consents<'a>(&self, user: &'a U) -> BoxFuture<'a, Vec<ConnectedClient>>;
    fn revoke_consent<'a>(&self, user: &'a U, client: &'a str, is_own: IsOwn<'a>) -> BoxFuture<'a, ()>;
    fn create_code<'a>(&self, user: &'a U, row: AuthorizationCodeRow) -> BoxFuture<'a, ()>;
    fn take_code<'a>(&self, code_hash: &'a str) -> BoxFuture<'a, Option<AuthorizationCode<U>>>;
    fn create_token<'a>(&self, user: &'a U, row: OauthTokenRow) -> BoxFuture<'a, OauthToken>;
    fn find_token<'a>(&self, token_hash: &'a str) -> BoxFuture<'a, Option<OauthCredential<U>>>;
    fn find_refresh_token<'a>(&self, refresh_token_hash: &'a str) -> BoxFuture<'a, Option<OauthCredential<U>>>;
    fn revoke_token<'a>(&self, id: &'a str) -> BoxFuture<'a, bool>;
    fn rotate_token<'a>(&self, id: &'a str, user: &'a U, row: OauthTokenRow) -> BoxFuture<'a, Option<OauthToken>>;
    fn revoke_tokens<'a>(&self, user: &'a U, client: &'a str, is_own: IsOwn<'a>) -> BoxFuture<'a, ()>;
    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>>;
    fn prune(&self, before: Timestamp) -> BoxFuture<'static, u64>;
}

pub(crate) struct Store<S, U>(pub(crate) PhantomData<fn() -> (S, U)>);

impl<S: OauthStore<U>, U: Sync + 'static> UserOauthStore<U> for Store<S, U> {
    fn client<'a>(&self, client_id: &'a str) -> BoxFuture<'a, Option<OauthClient>> {
        Box::pin(S::client(client_id))
    }

    fn save_client(&self, row: OauthClientRow) -> BoxFuture<'static, OauthClient> {
        Box::pin(S::save_client(row))
    }

    fn consent<'a>(&self, user: &'a U, client: &'a str, resource: &'a str) -> BoxFuture<'a, Option<Consent>> {
        Box::pin(S::consent(user, client, resource))
    }

    fn save_consent<'a>(&self, user: &'a U, client: &'a str, consent: Consent) -> BoxFuture<'a, ()> {
        Box::pin(S::save_consent(user, client, consent))
    }

    fn consents<'a>(&self, user: &'a U) -> BoxFuture<'a, Vec<ConnectedClient>> {
        Box::pin(S::consents(user))
    }

    fn revoke_consent<'a>(&self, user: &'a U, client: &'a str, is_own: IsOwn<'a>) -> BoxFuture<'a, ()> {
        Box::pin(S::revoke_consent_at(user, client, is_own))
    }

    fn create_code<'a>(&self, user: &'a U, row: AuthorizationCodeRow) -> BoxFuture<'a, ()> {
        Box::pin(S::create_code(user, row))
    }

    fn take_code<'a>(&self, code_hash: &'a str) -> BoxFuture<'a, Option<AuthorizationCode<U>>> {
        Box::pin(S::take_code(code_hash))
    }

    fn create_token<'a>(&self, user: &'a U, row: OauthTokenRow) -> BoxFuture<'a, OauthToken> {
        Box::pin(S::create_token(user, row))
    }

    fn find_token<'a>(&self, token_hash: &'a str) -> BoxFuture<'a, Option<OauthCredential<U>>> {
        Box::pin(S::find_token(token_hash))
    }

    fn find_refresh_token<'a>(&self, refresh_token_hash: &'a str) -> BoxFuture<'a, Option<OauthCredential<U>>> {
        Box::pin(S::find_refresh_token(refresh_token_hash))
    }

    fn revoke_token<'a>(&self, id: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(S::revoke_token(id))
    }

    fn rotate_token<'a>(&self, id: &'a str, user: &'a U, row: OauthTokenRow) -> BoxFuture<'a, Option<OauthToken>> {
        Box::pin(S::rotate_token(id, user, row))
    }

    fn revoke_tokens<'a>(&self, user: &'a U, client: &'a str, is_own: IsOwn<'a>) -> BoxFuture<'a, ()> {
        Box::pin(S::revoke_tokens_at(user, client, is_own))
    }

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>> {
        Box::pin(S::forget_user(user))
    }

    fn prune(&self, before: Timestamp) -> BoxFuture<'static, u64> {
        Box::pin(S::prune(before))
    }
}
