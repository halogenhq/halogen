//! Enterprise-managed authorization: MCP's extension `io.modelcontextprotocol/enterprise-managed-authorization`
//! (specification revision 2026-07-28), a profile of the IETF's Identity Assertion JWT Authorization
//! Grant (draft-ietf-oauth-identity-assertion-authz-grant, written against revision 06 and checked
//! against revision 04, which the extension cites).
//!
//! A user signs in to an MCP client through the organization's identity provider. The client
//! exchanges that sign-in at the identity provider for an ID-JAG, which the identity provider issues
//! only when the organization's policy lets that user use that client with this panel, and presents
//! it at the panel's token endpoint with the grant type [`JWT_BEARER`]. No browser reaches the
//! consent page: the identity provider's policy is the grant, and the user's policies still cap it
//! at each call (D49).
//!
//! The deploy names the one identity provider it trusts in the [`EnterpriseAuthorization`] config
//! section, from `HALOGEN_MCP_IDP_ISSUER`, `HALOGEN_MCP_IDP_JWKS_URI`, `HALOGEN_MCP_IDP_ALGORITHMS`
//! and, for a multi-tenant issuer, `HALOGEN_MCP_IDP_TENANT`. Without an issuer the grant is off, the
//! server's metadata doesn't list it, and an ID-JAG is refused.
//!
//! [`validate`] checks an ID-JAG by the draft's section 4.4.1, each failure an `invalid_grant` that
//! issues nothing:
//!
//! - its header's `typ` is `oauth-id-jag+jwt`;
//! - its signature verifies against the issuer's JWK set with one of the issuer's allowed algorithms,
//!   RS256 and ES256 unless set, never `none` nor a shared secret: the hardened client of
//!   [`client_metadata`] fetches the set, and the cache keeps it;
//! - `iss` is the trusted issuer, with its `tenant` for a multi-tenant one;
//! - `aud` is this panel's authorization server's issuer identifier, alone;
//! - `client_id` is the client that authenticated at the token endpoint;
//! - `exp` hasn't passed and is at most an hour away, `iat` and `nbf` aren't in the future, and each
//!   `jti` is accepted once, kept in the cache until its `exp` (the draft's section 4.4.4);
//! - `resource`, when present, is this panel's MCP URL alone.
//!
//! [`exchange`] then finds the user: the identity provider's subject linked to a user through the
//! panel's [`EnterpriseIdentities`], or the first time, a user whose verified email address is the
//! assertion's `email`, as the extension's account linking describes. A subject that matches no user
//! is refused, never created, and the panel's access rule runs as it does at login. The grant is the
//! assertion's `scope` read as [`Scope`]s, the unknown ones dropped, and `read` without one.

use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::jwk::{AlgorithmParameters, Jwk, JwkSet, KeyAlgorithm, KeyOperations, PublicKeyUse};
use jsonwebtoken::{Algorithm, AlgorithmFamily, DecodingKey, Header, Validation};
use laravel::auth::Authenticatable;
use laravel::cache;
use laravel::config::Section;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::client_metadata::{self, FetchError};
use crate::ai::{Grant, ResourceScope, Scope};
use crate::events::{self, AiClientAuthorized, AiGrantRefused};
use crate::resource::BoxFuture;
use crate::{Panel, PanelId};

/// The grant type of a JWT authorization grant (RFC 7523), which a client presents an ID-JAG with,
/// and which the server's metadata lists in `grant_types_supported` while the grant is on.
pub const JWT_BEARER: &str = "urn:ietf:params:oauth:grant-type:jwt-bearer";

/// The ID-JAG's grant profile, which the server's metadata lists in
/// `authorization_grant_profiles_supported` while the grant is on (the extension's section 6).
pub const ID_JAG_PROFILE: &str = "urn:ietf:params:oauth:grant-profile:id-jag";

/// The `typ` of an ID-JAG's header.
const ID_JAG_TYPE: &str = "oauth-id-jag+jwt";

/// The clock skew that `exp`, `nbf` and `iat` allow, in seconds.
const LEEWAY_SECONDS: i64 = 60;

/// The longest an ID-JAG may stay valid from now, in seconds: identity providers issue them for
/// minutes, and the cache keeps each `jti` until its `exp`.
const MAX_LIFETIME_SECONDS: i64 = 60 * 60;

/// The most an identity provider's JWK set may weigh.
const MAX_JWKS_BYTES: usize = 64 * 1024;

/// How often an assertion signed with an unknown key may fetch the JWK set again, in seconds, so
/// that key rotation goes through and forged `kid`s can't hammer the identity provider.
const JWKS_REFRESH_SECONDS: i64 = 60;

/// The longest an issuer named in a refused assertion is when its event records it.
const MAX_LOGGED_ISSUER: usize = 255;

/// The identity provider that the deploy trusts for enterprise-managed authorization: the
/// `halogen.mcp.enterprise` section of the configuration, which each panel loads from the
/// environment. An application may set it in `src/app.rs` with
/// `config.section_mut::<EnterpriseAuthorization>()`.
///
/// ```text
/// HALOGEN_MCP_IDP_ISSUER=https://acme.okta.com
/// HALOGEN_MCP_IDP_JWKS_URI=https://acme.okta.com/oauth2/v1/keys
/// HALOGEN_MCP_IDP_ALGORITHMS=RS256,ES256
/// ```
#[derive(Debug, Clone, Section)]
pub struct EnterpriseAuthorization {
    /// The identity provider's issuer identifier (RFC 8414), which an ID-JAG's `iss` must be. The
    /// grant is off without it.
    #[env("HALOGEN_MCP_IDP_ISSUER")]
    pub issuer: Option<String>,
    /// The URL of the identity provider's JWK set, its metadata's `jwks_uri`, which must be an HTTPS
    /// URL on a public address.
    #[env("HALOGEN_MCP_IDP_JWKS_URI")]
    pub jwks_uri: Option<String>,
    /// The algorithms an ID-JAG may be signed with, such as `RS256` and `ES256`, which are the
    /// default. Asymmetric algorithms alone: a shared secret or `none` is a configuration error.
    #[env("HALOGEN_MCP_IDP_ALGORITHMS", separator = ",")]
    pub algorithms: Vec<String>,
    /// The tenant of a multi-tenant issuer whose users the panel serves, which an ID-JAG's `tenant`
    /// must be.
    #[env("HALOGEN_MCP_IDP_TENANT")]
    pub tenant: Option<String>,
}

impl EnterpriseAuthorization {
    /// Whether the grant is on: an issuer is set.
    pub fn is_enabled(&self) -> bool {
        self.issuer.as_deref().is_some_and(|issuer| !issuer.trim().is_empty())
    }

    /// The trusted issuer, or `None` while the grant is off.
    fn trusted(&self) -> laravel::Result<Option<TrustedIssuer>> {
        let Some(issuer) = self
            .issuer
            .as_deref()
            .map(str::trim)
            .filter(|issuer| !issuer.is_empty())
        else {
            return Ok(None);
        };
        let Some(jwks_uri) = self.jwks_uri.as_deref().map(str::trim).filter(|uri| !uri.is_empty()) else {
            return Err(laravel::Error::msg(
                "enterprise-managed authorization names an issuer without its JWK set: set HALOGEN_MCP_IDP_JWKS_URI",
            ));
        };
        let mut algorithms = Vec::new();
        for name in self
            .algorithms
            .iter()
            .map(|name| name.trim())
            .filter(|name| !name.is_empty())
        {
            match name.parse::<Algorithm>() {
                Ok(algorithm) if algorithm.family() != AlgorithmFamily::Hmac => algorithms.push(algorithm),
                _ => {
                    return Err(laravel::Error::msg(format!(
                        "HALOGEN_MCP_IDP_ALGORITHMS names `{name}`, which isn't an asymmetric JWS algorithm such as \
                         RS256 or ES256"
                    )));
                }
            }
        }
        if algorithms.is_empty() {
            algorithms = vec![Algorithm::RS256, Algorithm::ES256];
        }
        Ok(Some(TrustedIssuer {
            issuer: issuer.to_owned(),
            jwks_uri: jwks_uri.to_owned(),
            algorithms,
            tenant: self.tenant.clone().filter(|tenant| !tenant.trim().is_empty()),
        }))
    }
}

/// The trusted issuer of a section whose grant is on.
#[derive(Debug, Clone)]
struct TrustedIssuer {
    issuer: String,
    jwks_uri: String,
    algorithms: Vec<Algorithm>,
    tenant: Option<String>,
}

/// A token request with the grant type [`JWT_BEARER`], as the token endpoint read it.
#[derive(Debug, Clone, Copy)]
pub struct AssertionRequest<'a> {
    /// The request's `assertion`: the ID-JAG.
    pub assertion: &'a str,
    /// The ID of the client that authenticated at the token endpoint, as registered or the URL of
    /// its Client ID Metadata Document.
    pub client_id: &'a str,
    /// The issuer identifier of the panel's authorization server, which the ID-JAG's `aud` must be.
    pub issuer: &'a str,
    /// The panel's MCP URL, the one resource that the ID-JAG may name.
    pub resource: &'a str,
}

/// An ID-JAG that [`validate`] accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityAssertion {
    /// The identity provider's issuer identifier.
    pub issuer: String,
    /// The tenant of a multi-tenant issuer.
    pub tenant: Option<String>,
    /// The user's subject identifier at the identity provider.
    pub subject: String,
    /// The user's email address, as the identity provider asserts it.
    pub email: Option<String>,
    /// The client that the identity provider let act as the user.
    pub client_id: String,
    /// What the client may do: the assertion's scopes, the unknown ones dropped.
    pub grant: Grant,
    /// When the assertion stops being valid.
    pub expires_at: Timestamp,
}

impl IdentityAssertion {
    /// The identity that the assertion's issuer, tenant and subject name.
    pub fn identity(&self) -> EnterpriseIdentity {
        EnterpriseIdentity {
            issuer: self.issuer.clone(),
            tenant: self.tenant.clone(),
            subject: self.subject.clone(),
        }
    }
}

/// A user at the identity provider: unique by its issuer, its tenant for a multi-tenant issuer, and
/// its subject (the draft's section 6.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EnterpriseIdentity {
    /// The identity provider's issuer identifier.
    pub issuer: String,
    /// The tenant of a multi-tenant issuer.
    pub tenant: Option<String>,
    /// The user's subject identifier at the identity provider.
    pub subject: String,
}

/// What [`exchange`] grants: the user the client acts as, and what it may do. The token endpoint
/// issues an access token for it that is short-lived, audience-restricted to `resource` (the
/// extension's section 5.1), and has no refresh token (the draft's section 4.4.4), and its response
/// names the grant as its `scope`.
#[derive(Debug, Clone)]
pub struct EnterpriseGrant<U> {
    /// The user the client acts as.
    pub user: U,
    /// The client.
    pub client_id: String,
    /// The identity provider that granted the access.
    pub issuer: String,
    /// What the client may do, which the user's policies cap at each call.
    pub grant: Grant,
    /// The panel's MCP URL, the access token's audience.
    pub resource: String,
}

/// The OAuth error of a refused grant (RFC 6749, section 5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalError {
    /// Enterprise-managed authorization is off.
    UnsupportedGrantType,
    /// The ID-JAG failed a validation rule: a new one from the identity provider may pass.
    InvalidGrant,
    /// None of the ID-JAG's scopes is one of the panel's.
    InvalidScope,
    /// The ID-JAG is valid, but it names no user of the panel or one whom the panel denies: a new
    /// ID-JAG won't pass (the draft's section 4.4.3).
    AccessDenied,
    /// The identity provider's JWK set couldn't be fetched, which a later try may get past.
    TemporarilyUnavailable,
}

impl RefusalError {
    /// The error's code, such as `invalid_grant`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnsupportedGrantType => "unsupported_grant_type",
            Self::InvalidGrant => "invalid_grant",
            Self::InvalidScope => "invalid_scope",
            Self::AccessDenied => "access_denied",
            Self::TemporarilyUnavailable => "temporarily_unavailable",
        }
    }

    /// The token endpoint's status for the error: `503` while the identity provider's keys can't be
    /// fetched, and `400` otherwise.
    pub const fn status(self) -> u16 {
        match self {
            Self::TemporarilyUnavailable => 503,
            _ => 400,
        }
    }
}

/// Why the token endpoint refused an ID-JAG, which its error response and
/// [`AiGrantRefused`] carry, never the assertion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The OAuth error.
    pub error: RefusalError,
    /// Why, as the error response's `error_description`, such as `the assertion expired`.
    pub reason: String,
}

impl Refusal {
    fn new(error: RefusalError, reason: impl Into<String>) -> Self {
        Self {
            error,
            reason: reason.into(),
        }
    }

    fn invalid(reason: impl Into<String>) -> Self {
        Self::new(RefusalError::InvalidGrant, reason)
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.error.as_str(), self.reason)
    }
}

/// The links between the identity provider's users and the panel's, which T54.5's host-generated
/// OAuth store keeps, so that Halogen names no database driver.
pub trait EnterpriseIdentityStore<U>: Send + Sync + 'static {
    /// The user whom `identity` is linked to.
    fn find(identity: &EnterpriseIdentity) -> impl Future<Output = laravel::Result<Option<U>>> + Send;

    /// The user whose email address is `email` and verified, the first time an identity signs in.
    fn find_verified(email: &str) -> impl Future<Output = laravel::Result<Option<U>>> + Send;

    /// Links `identity` to `user`, so that its later assertions find the user whatever their email.
    fn link(identity: &EnterpriseIdentity, user: &U) -> impl Future<Output = laravel::Result<()>> + Send;
}

/// The store of one host model, typed by the panel's user but not by the model.
trait UserIdentities<U>: Send + Sync {
    fn find<'a>(&self, identity: &'a EnterpriseIdentity) -> BoxFuture<'a, Option<U>>;

    fn find_verified<'a>(&self, email: &'a str) -> BoxFuture<'a, Option<U>>;

    fn link<'a>(&self, identity: &'a EnterpriseIdentity, user: &'a U) -> BoxFuture<'a, ()>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: EnterpriseIdentityStore<U>, U: Sync + 'static> UserIdentities<U> for Store<S, U> {
    fn find<'a>(&self, identity: &'a EnterpriseIdentity) -> BoxFuture<'a, Option<U>> {
        Box::pin(S::find(identity))
    }

    fn find_verified<'a>(&self, email: &'a str) -> BoxFuture<'a, Option<U>> {
        Box::pin(S::find_verified(email))
    }

    fn link<'a>(&self, identity: &'a EnterpriseIdentity, user: &'a U) -> BoxFuture<'a, ()> {
        Box::pin(S::link(identity, user))
    }
}

/// A panel's links between the identity provider's users and its own, kept in a host model's
/// [`EnterpriseIdentityStore`].
pub struct EnterpriseIdentities<U> {
    store: Arc<dyn UserIdentities<U>>,
}

impl<U> Clone for EnterpriseIdentities<U> {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
        }
    }
}

impl<U> fmt::Debug for EnterpriseIdentities<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EnterpriseIdentities").finish_non_exhaustive()
    }
}

impl<U: Sync + 'static> EnterpriseIdentities<U> {
    /// The links of the model `S`'s table.
    pub fn of<S: EnterpriseIdentityStore<U>>() -> Self {
        Self {
            store: Arc::new(Store::<S, U>(PhantomData)),
        }
    }

    /// The user whom `assertion` signs in: its linked user, or the first time, the user whose
    /// verified email address is its `email`, whom it links. `None` when it matches no user, who is
    /// never created.
    async fn user(&self, assertion: &IdentityAssertion) -> laravel::Result<Option<U>> {
        let identity = assertion.identity();
        if let Some(user) = self.store.find(&identity).await? {
            return Ok(Some(user));
        }
        let Some(email) = assertion.email.as_deref().filter(|email| !email.is_empty()) else {
            return Ok(None);
        };
        let Some(user) = self.store.find_verified(email).await? else {
            return Ok(None);
        };
        self.store.link(&identity, &user).await?;
        Ok(Some(user))
    }
}

/// Exchanges an ID-JAG for the grant of an access token at `panel`'s token endpoint, under the
/// configuration's [`EnterpriseAuthorization`]: [`validate`]s it, finds its user through
/// `identities` and runs the panel's access rule on them, as the login does. A grant dispatches
/// [`AiClientAuthorized`] with the issuer, and a refusal [`AiGrantRefused`] with the issuer that the
/// assertion named and the reason, from the address `ip`. The token endpoint then issues the token,
/// under its throttles.
///
/// # Errors
///
/// Fails when the section misconfigures the identity provider, its JWK set isn't a JWK set, or the
/// cache or the store fails. A refused grant is `Ok(Err(refusal))`.
pub async fn exchange<U, I>(
    panel: &Panel<U, I>,
    identities: &EnterpriseIdentities<U>,
    request: &AssertionRequest<'_>,
    ip: &str,
) -> laravel::Result<Result<EnterpriseGrant<U>, Refusal>>
where
    U: Authenticatable + Serialize,
    I: PanelId,
{
    let outcome = match validate(request).await? {
        Err(refusal) => Err(refusal),
        Ok(assertion) => match identities.user(&assertion).await? {
            None => Err(Refusal::new(
                RefusalError::AccessDenied,
                "the assertion's subject matches no user",
            )),
            Some(user) if !panel.access.check(&user).await?.allowed() => Err(Refusal::new(
                RefusalError::AccessDenied,
                "the panel denies the assertion's user",
            )),
            Some(user) => Ok(EnterpriseGrant {
                user,
                client_id: assertion.client_id,
                issuer: assertion.issuer,
                grant: assertion.grant,
                resource: request.resource.to_owned(),
            }),
        },
    };
    match &outcome {
        Ok(granted) => {
            events::dispatch_security(AiClientAuthorized {
                panel: panel.path.to_string(),
                actor: serde_json::to_value(granted.user.auth_id())?,
                client: granted.client_id.clone(),
                grant: granted.grant.clone(),
                issuer: Some(granted.issuer.clone()),
            })
            .await;
        }
        Err(refusal) => {
            events::dispatch_security(AiGrantRefused {
                panel: panel.path.to_string(),
                issuer: named_issuer(request.assertion),
                client: request.client_id.to_owned(),
                reason: refusal.reason.clone(),
                ip: ip.to_owned(),
            })
            .await;
        }
    }
    Ok(outcome)
}

/// Validates an ID-JAG by the draft's section 4.4.1 against the identity provider that the
/// configuration's [`EnterpriseAuthorization`] trusts, and accepts its `jti` once. An
/// [`unsupported_grant_type`](RefusalError::UnsupportedGrantType) while the grant is off.
///
/// # Errors
///
/// Fails when the section misconfigures the identity provider, its JWK set isn't a JWK set, or the
/// cache fails. A refused assertion is `Ok(Err(refusal))`.
pub async fn validate(request: &AssertionRequest<'_>) -> laravel::Result<Result<IdentityAssertion, Refusal>> {
    let trusted = match laravel::config().get::<EnterpriseAuthorization>() {
        Some(section) => section.trusted()?,
        None => None,
    };
    let Some(trusted) = trusted else {
        return Ok(Err(Refusal::new(
            RefusalError::UnsupportedGrantType,
            "enterprise-managed authorization is off",
        )));
    };
    let header = match header(&trusted, request.assertion) {
        Ok(header) => header,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let mut keys = match jwks(&trusted, false).await? {
        Ok(keys) => keys,
        Err(refusal) => return Ok(Err(refusal)),
    };
    if candidates(&keys, &header).next().is_none() {
        keys = match jwks(&trusted, true).await? {
            Ok(keys) => keys,
            Err(refusal) => return Ok(Err(refusal)),
        };
    }
    let now = laravel::now().timestamp();
    let Verified { assertion, jti } = match verify(&trusted, &keys, &header, request, now) {
        Ok(verified) => verified,
        Err(refusal) => return Ok(Err(refusal)),
    };
    // Last, so that an assertion that fails another rule doesn't use up its `jti`.
    let key = format!(
        "halogen.mcp.id_jag:{}",
        hex::encode(Sha256::digest(format!("{}\n{jti}", assertion.issuer)))
    );
    let lifetime = (assertion.expires_at.as_second() - now.as_second() + LEEWAY_SECONDS).max(1);
    if !cache::add(&key, true, lifetime.seconds()).await? {
        return Ok(Err(Refusal::invalid("the assertion was already used")));
    }
    Ok(Ok(assertion))
}

/// The assertion's header, when its `typ` is an ID-JAG's and its algorithm one the issuer allows.
fn header(trusted: &TrustedIssuer, assertion: &str) -> Result<Header, Refusal> {
    let header = jsonwebtoken::decode_header(assertion).map_err(|_| Refusal::invalid("the assertion isn't a JWT"))?;
    if !header.typ.as_deref().is_some_and(is_id_jag_type) {
        return Err(Refusal::invalid("the assertion's typ isn't oauth-id-jag+jwt"));
    }
    if !trusted.algorithms.contains(&header.alg) {
        return Err(Refusal::invalid(format!(
            "the assertion's algorithm {:?} isn't one the issuer is allowed",
            header.alg
        )));
    }
    Ok(header)
}

/// Whether a header's `typ` names an ID-JAG, which RFC 7515 lets omit `application/` and compares
/// without case.
fn is_id_jag_type(typ: &str) -> bool {
    let typ = typ.to_ascii_lowercase();
    typ.strip_prefix("application/").unwrap_or(&typ) == ID_JAG_TYPE
}

/// The issuer's JWK set, from the cache unless `refresh` asks to fetch it again, which it does at
/// most once a minute.
async fn jwks(trusted: &TrustedIssuer, refresh: bool) -> laravel::Result<Result<JwkSet, Refusal>> {
    let hash = hex::encode(Sha256::digest(&trusted.jwks_uri));
    let key = format!("halogen.mcp.jwks:{hash}");
    if let Some(keys) = cache::get::<JwkSet>(&key).await? {
        let refreshed = format!("halogen.mcp.jwks.refreshed:{hash}");
        if !refresh || !cache::add(&refreshed, true, JWKS_REFRESH_SECONDS.seconds()).await? {
            return Ok(Ok(keys));
        }
    }
    match client_metadata::fetch::<JwkSet>(&trusted.jwks_uri, MAX_JWKS_BYTES).await {
        Ok(fetched) => {
            cache::put(&key, &fetched.body, fetched.fresh_seconds().seconds()).await?;
            Ok(Ok(fetched.body))
        }
        Err(FetchError::Unavailable(reason)) => Ok(Err(Refusal::new(
            RefusalError::TemporarilyUnavailable,
            format!("the identity provider's keys can't be fetched: {reason}"),
        ))),
        Err(FetchError::Refused(reason)) => Err(laravel::Error::msg(format!(
            "HALOGEN_MCP_IDP_JWKS_URI doesn't serve a JWK set: {reason}"
        ))),
    }
}

/// The keys of the set that may have signed an assertion with `header`: those with its `kid`, or
/// every key when it names none, for signatures with its algorithm.
fn candidates<'a>(keys: &'a JwkSet, header: &'a Header) -> impl Iterator<Item = &'a Jwk> {
    keys.keys.iter().filter(move |jwk| {
        let kid = match (&header.kid, &jwk.common.key_id) {
            (Some(kid), Some(id)) => kid == id,
            (Some(_), None) => false,
            (None, _) => true,
        };
        kid && is_usable(jwk, header.alg)
    })
}

/// Whether `jwk` verifies signatures with `algorithm`: a public key of the algorithm's family,
/// meant for signatures, and for that algorithm when it names one.
fn is_usable(jwk: &Jwk, algorithm: Algorithm) -> bool {
    let family = matches!(
        (&jwk.algorithm, algorithm.family()),
        (AlgorithmParameters::RSA(_), AlgorithmFamily::Rsa)
            | (AlgorithmParameters::EllipticCurve(_), AlgorithmFamily::Ec)
            | (AlgorithmParameters::OctetKeyPair(_), AlgorithmFamily::Ed)
    );
    family
        && jwk
            .common
            .public_key_use
            .as_ref()
            .is_none_or(|key_use| *key_use == PublicKeyUse::Signature)
        && jwk
            .common
            .key_operations
            .as_ref()
            .is_none_or(|operations| operations.contains(&KeyOperations::Verify))
        && jwk
            .common
            .key_algorithm
            .is_none_or(|key_algorithm| key_algorithm == KeyAlgorithm::from(algorithm))
}

/// An ID-JAG's claims (the draft's section 3.1).
#[derive(Deserialize)]
struct Claims {
    iss: String,
    sub: String,
    aud: OneOrMany,
    client_id: String,
    jti: String,
    exp: i64,
    iat: i64,
    #[serde(default)]
    nbf: Option<i64>,
    #[serde(default)]
    resource: Option<OneOrMany>,
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    tenant: Option<String>,
    #[serde(default)]
    email: Option<String>,
}

/// A claim that is a string or an array of strings.
#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

impl OneOrMany {
    /// The one value, unless the array holds more or fewer.
    fn single(&self) -> Option<&str> {
        match self {
            Self::One(value) => Some(value),
            Self::Many(values) if values.len() == 1 => Some(&values[0]),
            Self::Many(_) => None,
        }
    }
}

/// A verified assertion with its `jti`, which [`validate`] then accepts once.
struct Verified {
    assertion: IdentityAssertion,
    jti: String,
}

/// Verifies an ID-JAG whose header is `header` against the issuer's `keys` at `now`, by every rule of
/// the draft's section 4.4.1 but the `jti`'s single use.
fn verify(
    trusted: &TrustedIssuer,
    keys: &JwkSet,
    header: &Header,
    request: &AssertionRequest<'_>,
    now: Timestamp,
) -> Result<Verified, Refusal> {
    let mut validation = Validation::new(header.alg);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    validation.set_issuer(&[&trusted.issuer]);
    validation.set_audience(&[request.issuer]);
    // The times are checked below against the application's clock.
    validation.validate_exp = false;
    let mut verified = Err(Refusal::invalid("no key of the issuer's verifies the assertion"));
    for jwk in candidates(keys, header) {
        let Ok(key) = DecodingKey::from_jwk(jwk) else {
            continue;
        };
        match jsonwebtoken::decode::<Claims>(request.assertion, &key, &validation) {
            Err(error) if is_key_mismatch(error.kind()) => continue,
            decoded => {
                verified = decoded.map_err(|error| refusal(error.kind()));
                break;
            }
        }
    }
    let claims = verified?.claims;
    let now = now.as_second();

    if claims.aud.single() != Some(request.issuer) {
        return Err(Refusal::invalid(
            "the assertion's audience isn't this authorization server alone",
        ));
    }
    if let Some(tenant) = &trusted.tenant
        && claims.tenant.as_ref() != Some(tenant)
    {
        return Err(Refusal::invalid("the assertion's tenant isn't the trusted one"));
    }
    if claims.client_id != request.client_id {
        return Err(Refusal::invalid("the assertion is for another client"));
    }
    if claims.exp + LEEWAY_SECONDS <= now {
        return Err(Refusal::invalid("the assertion expired"));
    }
    if claims.exp > now + MAX_LIFETIME_SECONDS + LEEWAY_SECONDS {
        return Err(Refusal::invalid("the assertion is valid for longer than an hour"));
    }
    if claims.iat > now + LEEWAY_SECONDS || claims.nbf.is_some_and(|nbf| nbf > now + LEEWAY_SECONDS) {
        return Err(Refusal::invalid("the assertion isn't valid yet"));
    }
    if claims.jti.is_empty() || claims.sub.is_empty() {
        return Err(Refusal::invalid("the assertion has no jti or no subject"));
    }
    if let Some(resource) = &claims.resource
        && resource.single() != Some(request.resource)
    {
        return Err(Refusal::invalid("the assertion is for another resource"));
    }
    let grant = granted(claims.scope.as_deref())?;
    let expires_at =
        Timestamp::from_second(claims.exp).map_err(|_| Refusal::invalid("the assertion's exp isn't a time"))?;
    Ok(Verified {
        assertion: IdentityAssertion {
            issuer: claims.iss,
            tenant: claims.tenant,
            subject: claims.sub,
            email: claims.email,
            client_id: claims.client_id,
            grant,
            expires_at,
        },
        jti: claims.jti,
    })
}

/// Whether a decoding error says that the key didn't verify the signature, so that another key of
/// the set may.
fn is_key_mismatch(kind: &ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::InvalidSignature
            | ErrorKind::InvalidEcdsaKey
            | ErrorKind::InvalidEddsaKey
            | ErrorKind::InvalidRsaKey(_)
            | ErrorKind::InvalidKeyFormat
            | ErrorKind::InvalidAlgorithm
    )
}

/// The refusal of an assertion that the key verified but whose claims failed.
fn refusal(kind: &ErrorKind) -> Refusal {
    Refusal::invalid(match kind {
        ErrorKind::InvalidIssuer => "the assertion's issuer isn't the trusted one".to_owned(),
        ErrorKind::InvalidAudience => "the assertion's audience isn't this authorization server".to_owned(),
        ErrorKind::MissingRequiredClaim(claim) => format!("the assertion has no {claim}"),
        ErrorKind::Json(_) | ErrorKind::InvalidClaimFormat(_) => "the assertion's claims are malformed".to_owned(),
        _ => "the assertion isn't valid".to_owned(),
    })
}

/// The grant of an assertion's `scope`: its scopes that are [`Scope`]s, each over every resource or
/// narrowed to one, the others dropped, and `read` when it names none.
fn granted(scope: Option<&str>) -> Result<Grant, Refusal> {
    let Some(scope) = scope else {
        return Ok(Grant::new([Scope::Read]));
    };
    let grant: Grant = scope
        .split(' ')
        .filter_map(|token| token.parse::<ResourceScope>().ok())
        .collect();
    if grant.is_empty() {
        return Err(Refusal::new(
            RefusalError::InvalidScope,
            "none of the assertion's scopes is one of the panel's",
        ));
    }
    Ok(grant)
}

/// The issuer that a refused assertion named, unverified, for its event alone.
fn named_issuer(assertion: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Named {
        iss: Option<String>,
    }
    let iss = jsonwebtoken::dangerous::insecure_decode_claims::<Named>(assertion)
        .ok()?
        .iss?;
    Some(iss.chars().take(MAX_LOGGED_ISSUER).collect())
}

#[cfg(test)]
mod tests {
    use jsonwebtoken::{EncodingKey, encode};
    use laravel::Application;
    use laravel::http::client;
    use p256::pkcs8::EncodePrivateKey;
    use serde_json::{Value, json};

    use super::*;

    const ISSUER: &str = "https://acme.idp.example";
    const JWKS_URI: &str = "https://acme.idp.example/oauth2/v1/keys";
    const AUTHORIZATION_SERVER: &str = "https://forge.test/admin";
    const MCP: &str = "https://forge.test/admin/mcp";
    const CLIENT: &str = "https://claude.ai/oauth/mcp-oauth-client-metadata";
    const NOW: i64 = 1_796_000_000;

    /// An identity provider's ES256 signing key, generated for the test, with its JWK.
    struct SigningKey {
        encoding: EncodingKey,
        jwk: Jwk,
    }

    impl SigningKey {
        fn generate(kid: &str) -> Self {
            let secret = loop {
                let mut bytes = [0_u8; 32];
                getrandom::fill(&mut bytes).unwrap();
                if let Ok(secret) = p256::SecretKey::from_slice(&bytes) {
                    break secret;
                }
            };
            let encoding = EncodingKey::from_ec_der(secret.to_pkcs8_der().unwrap().as_bytes());
            let mut jwk = Jwk::from_encoding_key(&encoding, Algorithm::ES256).unwrap();
            jwk.common.key_id = Some(kid.to_owned());
            Self { encoding, jwk }
        }

        fn sign(&self, header: Header, claims: &Value) -> String {
            encode(&header, claims, &self.encoding).unwrap()
        }
    }

    fn id_jag_header(kid: &str) -> Header {
        let mut header = Header::new(Algorithm::ES256);
        header.typ = Some("oauth-id-jag+jwt".to_owned());
        header.kid = Some(kid.to_owned());
        header
    }

    fn claims() -> Value {
        json!({
            "jti": "9e43f81b64a33f20116179",
            "iss": ISSUER,
            "sub": "U019488227",
            "email": "linh@forge.test",
            "aud": AUTHORIZATION_SERVER,
            "resource": MCP,
            "client_id": CLIENT,
            "exp": NOW + 300,
            "iat": NOW,
            "scope": "read write:posts chat.history",
        })
    }

    fn trusted() -> TrustedIssuer {
        EnterpriseAuthorization {
            issuer: Some(ISSUER.to_owned()),
            jwks_uri: Some(JWKS_URI.to_owned()),
            algorithms: Vec::new(),
            tenant: None,
        }
        .trusted()
        .unwrap()
        .unwrap()
    }

    fn request(assertion: &str) -> AssertionRequest<'_> {
        AssertionRequest {
            assertion,
            client_id: CLIENT,
            issuer: AUTHORIZATION_SERVER,
            resource: MCP,
        }
    }

    /// Verifies `assertion` against `keys` as the issuer `trusted` at the test's time.
    fn check(trusted: &TrustedIssuer, keys: &JwkSet, assertion: &str) -> Result<IdentityAssertion, Refusal> {
        let header = header(trusted, assertion)?;
        let now = Timestamp::from_second(NOW).unwrap();
        verify(trusted, keys, &header, &request(assertion), now).map(|verified| verified.assertion)
    }

    /// The reason that an assertion signed by `key` with `header` and `claims` is refused.
    fn refused(key: &SigningKey, header: Header, claims: &Value) -> String {
        let keys = JwkSet {
            keys: vec![key.jwk.clone()],
        };
        let refusal = check(&trusted(), &keys, &key.sign(header, claims)).unwrap_err();
        assert_eq!(refusal.error, RefusalError::InvalidGrant, "{refusal}");
        refusal.reason
    }

    fn with(changes: Value) -> Value {
        let mut claims = claims();
        for (name, value) in changes.as_object().unwrap() {
            match value {
                Value::Null => claims.as_object_mut().unwrap().remove(name),
                value => claims.as_object_mut().unwrap().insert(name.clone(), value.clone()),
            };
        }
        claims
    }

    #[test]
    fn a_valid_id_jag_grants_its_known_scopes_to_its_subject() {
        let key = SigningKey::generate("k1");
        let keys = JwkSet {
            keys: vec![key.jwk.clone()],
        };
        let assertion = check(&trusted(), &keys, &key.sign(id_jag_header("k1"), &claims())).unwrap();
        assert_eq!(assertion.issuer, ISSUER);
        assert_eq!(assertion.subject, "U019488227");
        assert_eq!(assertion.email.as_deref(), Some("linh@forge.test"));
        assert_eq!(assertion.client_id, CLIENT);
        assert_eq!(assertion.grant.to_string(), "read write:posts");
        assert_eq!(assertion.expires_at.as_second(), NOW + 300);
    }

    #[test]
    fn the_typ_must_be_an_id_jag_s() {
        let key = SigningKey::generate("k1");
        let mut header = id_jag_header("k1");
        header.typ = Some("JWT".to_owned());
        assert!(refused(&key, header, &claims()).contains("typ"));
        let mut header = id_jag_header("k1");
        header.typ = None;
        assert!(refused(&key, header, &claims()).contains("typ"));
        let mut header = id_jag_header("k1");
        header.typ = Some("application/OAUTH-ID-JAG+JWT".to_owned());
        let keys = JwkSet {
            keys: vec![key.jwk.clone()],
        };
        assert!(check(&trusted(), &keys, &key.sign(header, &claims())).is_ok());
    }

    #[test]
    fn the_signature_must_verify_with_an_allowed_algorithm_and_a_key_of_the_issuer() {
        let key = SigningKey::generate("k1");
        let other = SigningKey::generate("k1");
        let keys = JwkSet {
            keys: vec![key.jwk.clone()],
        };
        let forged = check(&trusted(), &keys, &other.sign(id_jag_header("k1"), &claims())).unwrap_err();
        assert!(forged.reason.contains("no key"), "{forged}");

        let unknown = check(&trusted(), &keys, &key.sign(id_jag_header("k2"), &claims())).unwrap_err();
        assert!(unknown.reason.contains("no key"), "{unknown}");

        let mut only_rsa = trusted();
        only_rsa.algorithms = vec![Algorithm::RS256];
        let disallowed = check(&only_rsa, &keys, &key.sign(id_jag_header("k1"), &claims())).unwrap_err();
        assert!(disallowed.reason.contains("algorithm"), "{disallowed}");

        let mut header = id_jag_header("k1");
        header.alg = Algorithm::HS256;
        let hmac = encode(
            &header,
            &claims(),
            &EncodingKey::from_secret(b"a shared secret").unwrap(),
        )
        .unwrap();
        assert!(
            check(&trusted(), &keys, &hmac)
                .unwrap_err()
                .reason
                .contains("algorithm")
        );

        let none = format!(
            "{}.{}.",
            base64_url(br#"{"alg":"none","typ":"oauth-id-jag+jwt"}"#),
            base64_url(claims().to_string().as_bytes())
        );
        assert_eq!(
            check(&trusted(), &keys, &none).unwrap_err().error,
            RefusalError::InvalidGrant
        );
    }

    #[test]
    fn a_key_meant_for_another_use_or_algorithm_never_verifies() {
        let key = SigningKey::generate("k1");
        let mut encryption = key.jwk.clone();
        encryption.common.public_key_use = Some(PublicKeyUse::Encryption);
        let mut es384 = key.jwk.clone();
        es384.common.key_algorithm = Some(KeyAlgorithm::ES384);
        for jwk in [encryption, es384] {
            let keys = JwkSet { keys: vec![jwk] };
            assert!(check(&trusted(), &keys, &key.sign(id_jag_header("k1"), &claims())).is_err());
        }
    }

    #[test]
    fn a_key_without_a_kid_is_tried_when_the_header_names_none() {
        let key = SigningKey::generate("k1");
        let other = SigningKey::generate("k0");
        let keys = JwkSet {
            keys: vec![other.jwk.clone(), key.jwk.clone()],
        };
        let mut header = id_jag_header("k1");
        header.kid = None;
        assert!(check(&trusted(), &keys, &key.sign(header, &claims())).is_ok());
    }

    #[test]
    fn the_issuer_must_be_the_trusted_one_with_its_tenant() {
        let key = SigningKey::generate("k1");
        let header = || id_jag_header("k1");
        assert!(refused(&key, header(), &with(json!({ "iss": "https://evil.example" }))).contains("issuer"));
        assert!(refused(&key, header(), &with(json!({ "iss": null }))).contains("malformed"));

        let mut tenanted = trusted();
        tenanted.tenant = Some("acme".to_owned());
        let keys = JwkSet {
            keys: vec![key.jwk.clone()],
        };
        let no_tenant = check(&tenanted, &keys, &key.sign(header(), &claims())).unwrap_err();
        assert!(no_tenant.reason.contains("tenant"), "{no_tenant}");
        let other = check(
            &tenanted,
            &keys,
            &key.sign(header(), &with(json!({ "tenant": "globex" }))),
        )
        .unwrap_err();
        assert!(other.reason.contains("tenant"), "{other}");
        let acme = check(
            &tenanted,
            &keys,
            &key.sign(header(), &with(json!({ "tenant": "acme" }))),
        )
        .unwrap();
        assert_eq!(acme.tenant.as_deref(), Some("acme"));
    }

    #[test]
    fn the_audience_must_be_this_authorization_server_alone() {
        let key = SigningKey::generate("k1");
        let header = || id_jag_header("k1");
        assert!(refused(&key, header(), &with(json!({ "aud": "https://other.test" }))).contains("audience"));
        let both = with(json!({ "aud": [AUTHORIZATION_SERVER, "https://other.test"] }));
        assert!(refused(&key, header(), &both).contains("audience"));
        assert!(refused(&key, header(), &with(json!({ "aud": null }))).contains("malformed"));
        let keys = JwkSet {
            keys: vec![key.jwk.clone()],
        };
        let array = with(json!({ "aud": [AUTHORIZATION_SERVER] }));
        assert!(check(&trusted(), &keys, &key.sign(header(), &array)).is_ok());
    }

    #[test]
    fn the_client_must_be_the_one_that_authenticated() {
        let key = SigningKey::generate("k1");
        let other = with(json!({ "client_id": "https://evil.example/client" }));
        assert!(refused(&key, id_jag_header("k1"), &other).contains("another client"));
        assert!(refused(&key, id_jag_header("k1"), &with(json!({ "client_id": null }))).contains("malformed"));
    }

    #[test]
    fn the_times_must_hold_within_a_minute_of_skew() {
        let key = SigningKey::generate("k1");
        let header = || id_jag_header("k1");
        assert!(refused(&key, header(), &with(json!({ "exp": NOW - 61 }))).contains("expired"));
        assert!(refused(&key, header(), &with(json!({ "exp": NOW + 2 * 3600 }))).contains("longer"));
        assert!(refused(&key, header(), &with(json!({ "iat": NOW + 120 }))).contains("yet"));
        assert!(refused(&key, header(), &with(json!({ "nbf": NOW + 120 }))).contains("yet"));
        assert!(refused(&key, header(), &with(json!({ "exp": null }))).contains("malformed"));
        assert!(refused(&key, header(), &with(json!({ "iat": null }))).contains("malformed"));
        assert!(refused(&key, header(), &with(json!({ "jti": null }))).contains("malformed"));
        let keys = JwkSet {
            keys: vec![key.jwk.clone()],
        };
        assert!(
            check(
                &trusted(),
                &keys,
                &key.sign(header(), &with(json!({ "exp": NOW - 30 })))
            )
            .is_ok()
        );
    }

    #[test]
    fn a_resource_must_be_this_panel_s_mcp_url_and_may_be_absent() {
        let key = SigningKey::generate("k1");
        let header = || id_jag_header("k1");
        let other = with(json!({ "resource": "https://other.test/mcp" }));
        assert!(refused(&key, header(), &other).contains("another resource"));
        let many = with(json!({ "resource": [MCP, "https://other.test/mcp"] }));
        assert!(refused(&key, header(), &many).contains("another resource"));
        let keys = JwkSet {
            keys: vec![key.jwk.clone()],
        };
        assert!(
            check(
                &trusted(),
                &keys,
                &key.sign(header(), &with(json!({ "resource": null })))
            )
            .is_ok()
        );
        assert!(
            check(
                &trusted(),
                &keys,
                &key.sign(header(), &with(json!({ "resource": [MCP] })))
            )
            .is_ok()
        );
    }

    #[test]
    fn the_scopes_are_the_panel_s_unknown_ones_dropped_and_read_without_any() {
        assert_eq!(granted(None).unwrap().to_string(), "read");
        assert_eq!(
            granted(Some("read:posts actions openid")).unwrap().to_string(),
            "read:posts actions"
        );
        assert_eq!(
            granted(Some("openid chat.read")).unwrap_err().error,
            RefusalError::InvalidScope
        );
        assert_eq!(granted(Some("")).unwrap_err().error, RefusalError::InvalidScope);
    }

    #[test]
    fn the_section_turns_the_grant_on_with_asymmetric_algorithms_alone() {
        let mut section = EnterpriseAuthorization {
            issuer: None,
            jwks_uri: None,
            algorithms: Vec::new(),
            tenant: None,
        };
        assert!(!section.is_enabled());
        assert!(section.trusted().unwrap().is_none());
        section.issuer = Some(ISSUER.to_owned());
        assert!(section.is_enabled());
        assert!(section.trusted().is_err());
        section.jwks_uri = Some(JWKS_URI.to_owned());
        assert_eq!(
            section.trusted().unwrap().unwrap().algorithms,
            [Algorithm::RS256, Algorithm::ES256]
        );
        section.algorithms = vec!["PS256".to_owned(), " EdDSA".to_owned()];
        assert_eq!(
            section.trusted().unwrap().unwrap().algorithms,
            [Algorithm::PS256, Algorithm::EdDSA]
        );
        for invalid in ["HS256", "none", "RS1"] {
            section.algorithms = vec![invalid.to_owned()];
            assert!(section.trusted().is_err(), "{invalid}");
        }
    }

    #[test]
    fn a_refused_assertion_s_event_names_its_issuer_never_more() {
        let key = SigningKey::generate("k1");
        let assertion = key.sign(id_jag_header("k1"), &with(json!({ "iss": "x".repeat(400) })));
        assert_eq!(named_issuer(&assertion).unwrap().len(), MAX_LOGGED_ISSUER);
        assert_eq!(named_issuer("not a jwt"), None);
    }

    fn application() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                config.set(EnterpriseAuthorization {
                    issuer: Some(ISSUER.to_owned()),
                    jwks_uri: Some(JWKS_URI.to_owned()),
                    algorithms: vec!["ES256".to_owned()],
                    tenant: None,
                });
            })
            .create()
    }

    fn without_the_section() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    /// The claims of an assertion issued now with the ID `jti`.
    fn issued_now(jti: &str) -> Value {
        let now = laravel::now().timestamp().as_second();
        with(json!({ "jti": jti, "exp": now + 300, "iat": now }))
    }

    #[laravel::test(app = application)]
    async fn each_jti_is_accepted_once_and_the_keys_are_fetched_once(_app: Application) {
        let key = SigningKey::generate("k1");
        let http = client::fake()
            .with(JWKS_URI, json!({ "keys": [key.jwk] }))
            .prevent_stray_requests();
        let assertion = key.sign(id_jag_header("k1"), &issued_now("first"));

        assert!(validate(&request(&assertion)).await.unwrap().is_ok());
        let replay = validate(&request(&assertion)).await.unwrap().unwrap_err();
        assert_eq!(replay.reason, "the assertion was already used");
        let next = key.sign(id_jag_header("k1"), &issued_now("next"));
        assert!(validate(&request(&next)).await.unwrap().is_ok());
        http.assert_sent_count(1);
    }

    #[laravel::test(app = application)]
    async fn a_rotated_key_fetches_the_set_again_at_most_once_a_minute(_app: Application) {
        let old = SigningKey::generate("k1");
        let new = SigningKey::generate("k2");
        let http = client::fake().with(
            JWKS_URI,
            client::sequence()
                .push(json!({ "keys": [old.jwk] }))
                .push(json!({ "keys": [old.jwk, new.jwk] })),
        );
        let first = old.sign(id_jag_header("k1"), &issued_now("first"));
        assert!(validate(&request(&first)).await.unwrap().is_ok());
        let rotated = new.sign(id_jag_header("k2"), &issued_now("rotated"));
        assert!(validate(&request(&rotated)).await.unwrap().is_ok());

        let forged = SigningKey::generate("k3").sign(id_jag_header("k3"), &issued_now("forged"));
        let refusal = validate(&request(&forged)).await.unwrap().unwrap_err();
        assert!(refusal.reason.contains("no key"), "{refusal}");
        http.assert_sent_count(2);
    }

    #[laravel::test(app = application)]
    async fn an_unreachable_identity_provider_is_temporarily_unavailable(_app: Application) {
        let _http = client::fake().with(JWKS_URI, client::failed_connection());
        let key = SigningKey::generate("k1");
        let refusal = validate(&request(&key.sign(id_jag_header("k1"), &issued_now("first"))))
            .await
            .unwrap()
            .unwrap_err();
        assert_eq!(refusal.error, RefusalError::TemporarilyUnavailable);
        assert_eq!(refusal.error.status(), 503);
    }

    #[laravel::test(app = without_the_section)]
    async fn an_id_jag_is_refused_while_the_grant_is_off(_app: Application) {
        let http = client::fake();
        let key = SigningKey::generate("k1");
        let refusal = validate(&request(&key.sign(id_jag_header("k1"), &issued_now("first"))))
            .await
            .unwrap()
            .unwrap_err();
        assert_eq!(refusal.error, RefusalError::UnsupportedGrantType);
        http.assert_nothing_sent();
    }

    fn base64_url(bytes: &[u8]) -> String {
        use base64::Engine;
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
    }
}
