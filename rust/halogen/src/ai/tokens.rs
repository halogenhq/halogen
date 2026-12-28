use std::fmt;
use std::future::{Future, IntoFuture};
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use laravel::db::col;
use laravel::time::{SignedDuration, Timestamp, ToSpan, ZonedDateTimeArithmetic};
use subtle::ConstantTimeEq;

use super::Grant;
use crate::events::{self, AccessTokenCreated, AccessTokenRevoked};
use crate::hash::sha256_hex;
use crate::panel::AnyPanel;
use crate::resource::BoxFuture;

const ID_LENGTH: usize = 26;

const SECRET_LENGTH: usize = 40;

const CHECKSUM_LENGTH: usize = 8;

// A busy client doesn't write on every request.
const LAST_USED_RESOLUTION: SignedDuration = SignedDuration::from_mins(1);

/// A user's personal access token, as the account page lists it. It holds neither the plain text
/// nor its hash.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PersonalAccessToken {
    /// The row's ID, a ULID, which the plain text holds after its prefix.
    pub id: String,
    /// The panel that issued it, the only one that accepts it, by its path after its domain, such as
    /// `/admin` or `admin.example.com/`. Empty for a token issued before tokens belonged to their panel,
    /// which no panel accepts.
    pub panel: String,
    /// The name the user gave it, such as the client it's for.
    pub name: String,
    /// What the token lets an AI client do.
    pub grant: Grant,
    /// When the token last authenticated a request, to the minute.
    pub last_used_at: Option<Timestamp>,
    /// When the token stops working.
    pub expires_at: Timestamp,
    /// When the token was revoked, if it was.
    pub revoked_at: Option<Timestamp>,
    /// When the token was created.
    pub created_at: Timestamp,
}

impl PersonalAccessToken {
    /// The token `id` of the panel at `panel`, never used and not revoked.
    pub fn new(
        id: impl Into<String>,
        panel: impl Into<String>,
        name: impl Into<String>,
        grant: Grant,
        created_at: Timestamp,
        expires_at: Timestamp,
    ) -> Self {
        Self {
            id: id.into(),
            panel: panel.into(),
            name: name.into(),
            grant,
            last_used_at: None,
            expires_at,
            revoked_at: None,
            created_at,
        }
    }

    /// Whether the token authenticates requests at `now`: neither expired nor revoked.
    pub fn is_active(&self, now: Timestamp) -> bool {
        self.revoked_at.is_none() && self.expires_at > now
    }
}

/// Why [`AccessTokens::authenticate`] refused a bearer credential.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TokenRefusal {
    /// Malformed, unknown, expired, revoked, or another panel's.
    Invalid,
    /// Issued before tokens belonged to their panel: no panel accepts it, and its user creates a new one.
    WithoutPanel,
}

impl TokenRefusal {
    /// What the `401` tells the client, as its challenge's `error_description`.
    pub fn description(self) -> &'static str {
        match self {
            Self::Invalid => {
                "The credential is unknown, expired, revoked or for another server: send a token that works here."
            }
            Self::WithoutPanel => {
                "The token was issued before tokens belonged to a panel, and no panel accepts it: create a new one."
            }
        }
    }
}

/// A token just created, with the plain text that the client sends as `Authorization: Bearer ..`.
/// The plain text exists only here: the table holds its hash, so the response that shows it is the
/// only one that ever holds it. That response is `Cache-Control: no-store` and kept out of Inertia's
/// history, in the panel's encrypted history and with `dontRemember`.
///
/// Its `Debug` leaves the plain text out, and it doesn't implement `Serialize`, so the plain text
/// reaches a response or a log only through [`plain_text`](Self::plain_text).
pub struct NewAccessToken {
    token: PersonalAccessToken,
    plain_text: String,
}

impl NewAccessToken {
    /// The token that the client sends: the panel's [prefix](super::Mcp::token_prefix), the row's ID, 40
    /// random letters and digits, and the CRC32 of the ID and those letters in hex, which lets
    /// secret scanners match a leaked token by its prefix and check it offline.
    pub fn plain_text(&self) -> &str {
        &self.plain_text
    }

    /// The stored token.
    pub fn token(&self) -> &PersonalAccessToken {
        &self.token
    }

    /// The stored token, without the plain text.
    pub fn into_token(self) -> PersonalAccessToken {
        self.token
    }
}

impl fmt::Debug for NewAccessToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NewAccessToken")
            .field("token", &self.token)
            .finish_non_exhaustive()
    }
}

/// The row of a token to store, which [`AccessTokenStore::create`] inserts.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AccessTokenRow {
    /// The panel that issues the token, by its path after its domain.
    pub panel: String,
    /// The token's name.
    pub name: String,
    /// The SHA-256 of the token's random part, in lowercase hex.
    pub token_hash: String,
    /// What the token lets an AI client do, which the `scopes` column holds.
    pub grant: Grant,
    /// When the token stops working.
    pub expires_at: Timestamp,
}

impl AccessTokenRow {
    /// The row of a token of the panel at `panel`.
    pub fn new(
        panel: impl Into<String>,
        name: impl Into<String>,
        token_hash: impl Into<String>,
        grant: Grant,
        expires_at: Timestamp,
    ) -> Self {
        Self {
            panel: panel.into(),
            name: name.into(),
            token_hash: token_hash.into(),
            grant,
            expires_at,
        }
    }
}

/// A token's row as the guard reads it: the token, its user and its hash.
#[non_exhaustive]
pub struct TokenCredential<U> {
    /// The token's user.
    pub user: U,
    /// The token.
    pub token: PersonalAccessToken,
    /// The SHA-256 of the token's random part, in lowercase hex.
    pub token_hash: String,
}

impl<U> TokenCredential<U> {
    /// The credential of `user`, whose hash is `token_hash`.
    pub fn new(user: U, token: PersonalAccessToken, token_hash: impl Into<String>) -> Self {
        Self {
            user,
            token,
            token_hash: token_hash.into(),
        }
    }
}

impl<U> fmt::Debug for TokenCredential<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenCredential")
            .field("token", &self.token)
            .finish_non_exhaustive()
    }
}

/// The table of the users' personal access tokens, `halogen_access_tokens`, which the host's model
/// implements with `#[derive(halogen::AccessTokenStore)]` and `halogen:install --ai` writes with
/// its migration.
///
/// Each query of a user's tokens filters by the user's key and the panel's path, so that one of
/// another user's tokens, or of another panel, is a `404`. When the framework ships personal access
/// tokens, the panel moves to them, with the grant's scopes as their abilities and the same format, so
/// that issued tokens stay valid.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the personal access tokens of a `{U}`",
    label = "derive `halogen::AccessTokenStore` for this `#[model]`",
    note = "add `#[derive(halogen::AccessTokenStore)]` and `#[access_token(user = {U})]` to `{Self}`, or run \
            `halogen:install --ai`, which writes the model and its migration"
)]
pub trait AccessTokenStore<U>: Send + Sync + 'static {
    /// Stores `row` as one of the user's tokens, with a new ULID as its ID.
    fn create(user: &U, row: AccessTokenRow) -> impl Future<Output = laravel::Result<PersonalAccessToken>> + Send;

    /// The user's tokens of the panel at `panel` that aren't revoked, newest first, the expired ones
    /// included.
    fn tokens(user: &U, panel: &str) -> impl Future<Output = laravel::Result<Vec<PersonalAccessToken>>> + Send;

    /// The token whose ID is `id`, with its user and its hash, by the table's key. None when no row
    /// has the ID, `id` isn't a ULID, or the token's user no longer exists.
    fn find(id: &str) -> impl Future<Output = laravel::Result<Option<TokenCredential<U>>>> + Send;

    /// Sets the token's `last_used_at` to now.
    fn touch(id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Revokes one of the user's tokens of the panel at `panel`, which stops it at the next request. A
    /// `404` when the user has no such token with the ID that isn't revoked yet.
    fn revoke(user: &U, panel: &str, id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Deletes the tokens that expired or were revoked before `before`, and returns how many.
    fn prune(before: Timestamp) -> impl Future<Output = laravel::Result<u64>> + Send;

    /// Whether the database has the table, which `halogen:doctor` checks.
    fn has_table() -> impl Future<Output = laravel::Result<bool>> + Send
    where
        Self: laravel::model::Model + Sized,
    {
        async {
            let table = <Self as laravel::model::Model>::META.table;
            crate::model_database::connection::<Self>()?
                .schema()
                .has_table(table)
                .await
        }
    }

    /// How many tokens that are neither revoked nor expired have no panel, which every panel refuses,
    /// and which `halogen:doctor` counts.
    fn count_without_panel() -> impl Future<Output = laravel::Result<u64>> + Send
    where
        Self: laravel::model::Model + Sized,
    {
        async {
            crate::model_database::connection::<Self>()?
                .table(<Self as laravel::model::Model>::META.table)
                .filter(col("panel").eq("") & col("revoked_at").is_null() & col("expires_at").is_future())
                .count()
                .await
        }
    }
}

trait UserAccessTokens<U>: Send + Sync {
    fn create<'a>(&self, user: &'a U, row: AccessTokenRow) -> BoxFuture<'a, PersonalAccessToken>;

    fn tokens<'a>(&self, user: &'a U, panel: &'a str) -> BoxFuture<'a, Vec<PersonalAccessToken>>;

    fn find<'a>(&self, id: &'a str) -> BoxFuture<'a, Option<TokenCredential<U>>>;

    fn touch<'a>(&self, id: &'a str) -> BoxFuture<'a, ()>;

    fn revoke<'a>(&self, user: &'a U, panel: &'a str, id: &'a str) -> BoxFuture<'a, ()>;

    fn prune(&self, before: Timestamp) -> BoxFuture<'static, u64>;

    fn has_table(&self) -> BoxFuture<'static, bool>;

    fn count_without_panel(&self) -> BoxFuture<'static, u64>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: AccessTokenStore<U> + laravel::model::Model, U: Sync + 'static> UserAccessTokens<U> for Store<S, U> {
    fn create<'a>(&self, user: &'a U, row: AccessTokenRow) -> BoxFuture<'a, PersonalAccessToken> {
        Box::pin(S::create(user, row))
    }

    fn tokens<'a>(&self, user: &'a U, panel: &'a str) -> BoxFuture<'a, Vec<PersonalAccessToken>> {
        Box::pin(S::tokens(user, panel))
    }

    fn find<'a>(&self, id: &'a str) -> BoxFuture<'a, Option<TokenCredential<U>>> {
        Box::pin(S::find(id))
    }

    fn touch<'a>(&self, id: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(S::touch(id))
    }

    fn revoke<'a>(&self, user: &'a U, panel: &'a str, id: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(S::revoke(user, panel, id))
    }

    fn prune(&self, before: Timestamp) -> BoxFuture<'static, u64> {
        Box::pin(S::prune(before))
    }

    fn has_table(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_table())
    }

    fn count_without_panel(&self) -> BoxFuture<'static, u64> {
        Box::pin(S::count_without_panel())
    }
}

/// A panel's personal access tokens, kept in the store that
/// [`Panel::access_tokens`](crate::Panel::access_tokens) chose: it creates, lists and revokes a
/// user's tokens, and authenticates the token that a request carries.
pub struct AccessTokens<U> {
    store: Arc<dyn UserAccessTokens<U>>,
}

impl<U> Clone for AccessTokens<U> {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
        }
    }
}

impl<U> fmt::Debug for AccessTokens<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccessTokens").finish_non_exhaustive()
    }
}

impl<U: Authenticatable> AccessTokens<U> {
    /// The tokens of the model `S`'s table.
    pub fn of<S: AccessTokenStore<U> + laravel::model::Model>() -> Self {
        Self {
            store: Arc::new(Store::<S, U>(PhantomData)),
        }
    }

    /// A token of `panel` for `user` named `name`. Await it to store the token: `panel` alone accepts
    /// it, under its MCP settings' prefix, it lets a client do what
    /// [`grant`](PendingAccessToken::grant) says, and it stops working after
    /// [`expires_in`](PendingAccessToken::expires_in), the settings' longest lifetime unless set.
    pub fn create<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        name: impl Into<String>,
    ) -> PendingAccessToken<'a, U> {
        PendingAccessToken {
            tokens: self,
            panel,
            user,
            name: name.into(),
            grant: Grant::default(),
            expires_in: None,
        }
    }

    /// The user's tokens of `panel` that aren't revoked, newest first, the expired ones included.
    ///
    /// # Errors
    ///
    /// Fails when the tokens can't be read.
    pub async fn tokens(&self, panel: &AnyPanel<U>, user: &U) -> laravel::Result<Vec<PersonalAccessToken>> {
        self.store.tokens(user, &panel.channel_path()).await
    }

    /// The user and the token that `bearer`, the credential of an `Authorization: Bearer` header,
    /// authenticates at `panel`: it reads the row's ID from the token's end, loads the row by its key
    /// and compares the hash of the token's random part with the stored one in constant time. A
    /// malformed, unknown, expired or revoked token, and another panel's, is
    /// [`TokenRefusal::Invalid`], and one without a panel [`TokenRefusal::WithoutPanel`]. A use writes
    /// the token's `last_used_at` at most once a minute, and a failure to write it is reported without
    /// failing the request.
    ///
    /// # Errors
    ///
    /// Fails when the token can't be read.
    pub async fn authenticate(
        &self,
        panel: &AnyPanel<U>,
        bearer: &str,
    ) -> laravel::Result<Result<(U, PersonalAccessToken), TokenRefusal>> {
        let Some((id, secret)) = parse(bearer) else {
            return Ok(Err(TokenRefusal::Invalid));
        };
        let Some(TokenCredential {
            user,
            mut token,
            token_hash,
        }) = self.store.find(id).await?
        else {
            return Ok(Err(TokenRefusal::Invalid));
        };
        let now = laravel::now().timestamp();
        if !bool::from(sha256_hex(secret).as_bytes().ct_eq(token_hash.as_bytes())) || !token.is_active(now) {
            return Ok(Err(TokenRefusal::Invalid));
        }
        if token.panel.is_empty() {
            return Ok(Err(TokenRefusal::WithoutPanel));
        }
        if token.panel != panel.channel_path() {
            return Ok(Err(TokenRefusal::Invalid));
        }
        if token.last_used_at.is_none_or(|used| used + LAST_USED_RESOLUTION <= now) {
            match self.store.touch(&token.id).await {
                Ok(()) => token.last_used_at = Some(now),
                Err(error) => laravel::report(error),
            }
        }
        Ok(Ok((user, token)))
    }

    /// Revokes the token of `panel` and of `user` whose ID is `id`, on behalf of `actor`: the user, or
    /// an admin whom the policy lets revoke another user's AI access. Dispatches
    /// [`AccessTokenRevoked`](crate::events::AccessTokenRevoked).
    ///
    /// # Errors
    ///
    /// A `404` when the user has no such token that isn't revoked yet, or fails when it can't be
    /// written.
    pub async fn revoke(&self, panel: &AnyPanel<U>, actor: &U, user: &U, id: &str) -> laravel::Result<()> {
        let place = panel.channel_path();
        let token = self
            .store
            .tokens(user, &place)
            .await?
            .into_iter()
            .find(|token| token.id == id);
        let name = token.ok_or_else(|| laravel::abort(404))?.name;
        self.store.revoke(user, &place, id).await?;
        events::dispatch_security(AccessTokenRevoked {
            panel: panel.path.to_string(),
            actor: serde_json::to_value(actor.auth_id())?,
            user: serde_json::to_value(user.auth_id())?,
            token: id.to_owned(),
            name,
            ip: events::current_ip(),
        })
        .await;
        Ok(())
    }

    // Those of `panel` that still work, and whether the user had any.
    pub(crate) async fn revoke_all(&self, panel: &AnyPanel<U>, user: &U) -> laravel::Result<bool> {
        let place = panel.channel_path();
        let key = serde_json::to_value(user.auth_id())?;
        let now = laravel::now().timestamp();
        let mut had = false;
        for token in self.store.tokens(user, &place).await? {
            if !token.is_active(now) {
                continue;
            }
            self.store.revoke(user, &place, &token.id).await?;
            events::dispatch_security(AccessTokenRevoked {
                panel: panel.path.to_string(),
                actor: key.clone(),
                user: key.clone(),
                token: token.id,
                name: token.name,
                ip: events::current_ip(),
            })
            .await;
            had = true;
        }
        Ok(had)
    }
}

impl<U> AccessTokens<U> {
    /// Deletes the tokens that expired or were revoked more than a day ago, as `halogen:prune` does,
    /// and returns how many.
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

    pub(crate) async fn has_table(&self) -> laravel::Result<bool> {
        self.store.has_table().await
    }

    pub(crate) async fn count_without_panel(&self) -> laravel::Result<u64> {
        self.store.count_without_panel().await
    }
}

/// A token to create, from [`AccessTokens::create`]. Await it to store the token.
#[must_use = "a token is created only when awaited"]
pub struct PendingAccessToken<'a, U> {
    tokens: &'a AccessTokens<U>,
    panel: &'a AnyPanel<U>,
    user: &'a U,
    name: String,
    grant: Grant,
    expires_in: Option<ZonedDateTimeArithmetic>,
}

impl<U> fmt::Debug for PendingAccessToken<'_, U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingAccessToken")
            .field("name", &self.name)
            .field("grant", &self.grant)
            .field("expires_in", &self.expires_in)
            .finish_non_exhaustive()
    }
}

impl<U> PendingAccessToken<'_, U> {
    /// Lets the token do what `grant` says, such as `Grant::new([Scope::Read]).only(["posts"])`.
    pub fn grant(mut self, grant: Grant) -> Self {
        self.grant = grant;
        self
    }

    /// Stops the token after `lifetime`, such as `30.days()`, which is at most the panel's
    /// [`max_token_lifetime`](super::Mcp::max_token_lifetime).
    pub fn expires_in(mut self, lifetime: impl Into<ZonedDateTimeArithmetic>) -> Self {
        self.expires_in = Some(lifetime.into());
        self
    }
}

impl<'a, U: Authenticatable> IntoFuture for PendingAccessToken<'a, U> {
    type Output = laravel::Result<NewAccessToken>;
    type IntoFuture = BoxFuture<'a, NewAccessToken>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.store())
    }
}

impl<U: Authenticatable> PendingAccessToken<'_, U> {
    async fn store(self) -> laravel::Result<NewAccessToken> {
        if self.grant.is_empty() {
            return Err(laravel::abort_with(422, "An access token needs at least one scope."));
        }
        let mcp = self.panel.mcp_settings();
        let now = laravel::now();
        let out_of_range = |error| laravel::Error::msg(format!("the token's expiry is out of range: {error}"));
        let latest = now.checked_add(mcp.max_token_lifetime).map_err(out_of_range)?;
        let expires_at = match self.expires_in {
            Some(lifetime) => now.checked_add(lifetime).map_err(out_of_range)?,
            None => latest.clone(),
        };
        if expires_at > latest || expires_at <= now {
            return Err(laravel::abort_with(
                422,
                "An access token expires after its creation, within the panel's longest token lifetime.",
            ));
        }
        let secret = laravel::str::random(SECRET_LENGTH);
        let row = AccessTokenRow {
            panel: self.panel.channel_path(),
            name: self.name,
            token_hash: sha256_hex(&secret),
            grant: self.grant,
            expires_at: expires_at.timestamp(),
        };
        let token = self.tokens.store.create(self.user, row).await?;
        if token.id.len() != ID_LENGTH || !token.id.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return Err(laravel::Error::msg(format!(
                "the access token's ID `{}` isn't a ULID: give the model `id: Ulid`, as `halogen:install --ai` writes it",
                token.id
            )));
        }
        let actor = serde_json::to_value(self.user.auth_id())?;
        events::dispatch_security(AccessTokenCreated {
            panel: self.panel.path.to_string(),
            actor,
            token: token.id.clone(),
            name: token.name.clone(),
            grant: token.grant.clone(),
            expires_at: token.expires_at,
            ip: events::current_ip(),
        })
        .await;
        Ok(NewAccessToken {
            plain_text: plain_text(&mcp.token_prefix, &token.id, &secret),
            token,
        })
    }
}

fn plain_text(prefix: &str, id: &str, secret: &str) -> String {
    let body = format!("{id}{secret}");
    format!("{prefix}{body}{:08x}", crc32fast::hash(body.as_bytes()))
}

// Read from its end, so that a token keeps working when the panel's prefix changes.
fn parse(bearer: &str) -> Option<(&str, &str)> {
    let start = bearer.len().checked_sub(ID_LENGTH + SECRET_LENGTH + CHECKSUM_LENGTH)?;
    let token = bearer.get(start..)?;
    if !token.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return None;
    }
    let (body, checksum) = token.split_at(ID_LENGTH + SECRET_LENGTH);
    if checksum != format!("{:08x}", crc32fast::hash(body.as_bytes())) {
        return None;
    }
    Some(body.split_at(ID_LENGTH))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "01KC0Z3J1T6Q9M8V7X5N4B2A0R";

    #[test]
    fn a_token_is_the_prefix_the_id_the_secret_and_their_checksum() {
        let secret = "a".repeat(SECRET_LENGTH);
        let token = plain_text("forge_", ID, &secret);
        let body = format!("{ID}{secret}");
        assert_eq!(token, format!("forge_{body}{:08x}", crc32fast::hash(body.as_bytes())));
        assert_eq!(token.len(), "forge_".len() + 74);
        assert_eq!(parse(&token), Some((ID, secret.as_str())));
    }

    #[test]
    fn the_checksum_is_crc32() {
        assert_eq!(crc32fast::hash(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn a_token_reads_whatever_its_prefix() {
        let secret = "Z9".repeat(SECRET_LENGTH / 2);
        for prefix in ["", "halogen_", "forge_", "x"] {
            assert_eq!(
                parse(&plain_text(prefix, ID, &secret)),
                Some((ID, secret.as_str())),
                "{prefix}"
            );
        }
    }

    #[test]
    fn a_malformed_token_is_none_before_any_query() {
        let secret = "b".repeat(SECRET_LENGTH);
        let token = plain_text("halogen_", ID, &secret);
        assert_eq!(parse(&token[..token.len() - 1]), None, "too short");
        let mut flipped = token.clone().into_bytes();
        let last = flipped.len() - 9;
        flipped[last] = if flipped[last] == b'b' { b'c' } else { b'b' };
        assert_eq!(parse(&String::from_utf8(flipped).unwrap()), None, "the checksum fails");
        assert_eq!(
            parse(&format!("{}-{}", &token[..20], &token[21..])),
            None,
            "not alphanumeric"
        );
        assert_eq!(parse("é".repeat(40).as_str()), None, "not ASCII");
    }

    #[test]
    fn the_secret_is_stored_as_its_sha256_in_hex() {
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn a_token_is_active_until_it_expires_or_is_revoked() {
        let now = Timestamp::from_second(1_800_000_000).unwrap();
        let token = PersonalAccessToken {
            id: ID.to_owned(),
            panel: "/admin".to_owned(),
            name: "Claude Code".to_owned(),
            grant: Grant::new([super::super::Scope::Read]),
            last_used_at: None,
            expires_at: now + SignedDuration::from_hours(1),
            revoked_at: None,
            created_at: now,
        };
        assert!(token.is_active(now));
        assert!(!token.is_active(token.expires_at));
        let revoked = PersonalAccessToken {
            revoked_at: Some(now),
            ..token.clone()
        };
        assert!(!revoked.is_active(now));
    }

    #[test]
    fn a_new_token_s_debug_leaves_the_plain_text_out() {
        let now = Timestamp::from_second(1_800_000_000).unwrap();
        let token = NewAccessToken {
            token: PersonalAccessToken {
                id: ID.to_owned(),
                panel: "/admin".to_owned(),
                name: "CI".to_owned(),
                grant: Grant::default(),
                last_used_at: None,
                expires_at: now,
                revoked_at: None,
                created_at: now,
            },
            plain_text: "halogen_secret".to_owned(),
        };
        assert!(!format!("{token:?}").contains("halogen_secret"));
    }
}
