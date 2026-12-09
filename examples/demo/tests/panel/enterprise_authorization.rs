//! Enterprise-managed authorization, which The Forge doesn't place: its staff and freelancers sign in
//! with their own passwords or GitHub, and no workforce identity provider decides which AI clients
//! the newsroom may use. These tests turn it on for their own application through its config section,
//! with a fixture identity provider whose JWK set the HTTP fakes serve, and exchange its ID-JAGs for
//! the seeded staff.

use app::admin;
use app::models::{Role, User};
use halogen::ai::oauth::enterprise::{
    AssertionRequest, EnterpriseGrant, EnterpriseIdentities, EnterpriseIdentity, EnterpriseIdentityStore, Refusal,
    RefusalError, exchange,
};
use halogen::events::{AiClientAuthorized, AiGrantRefused};
use halogen::testing::prelude::*;
use jsonwebtoken::jwk::Jwk;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{cache, event};
use p256::pkcs8::EncodePrivateKey;

use crate::support::staff;

const ISSUER: &str = "https://forge.okta.example";
const JWKS_URI: &str = "https://forge.okta.example/oauth2/v1/keys";
const AUTHORIZATION_SERVER: &str = "http://localhost/admin";
const MCP: &str = "http://localhost/admin/mcp";
const CLAUDE: &str = "https://claude.ai/oauth/mcp-oauth-client-metadata";

/// The application with enterprise-managed authorization on, trusting the fixture identity provider.
fn with_identity_provider() -> Application {
    app::testing::configure()
        .with_envs([
            ("HALOGEN_MCP_IDP_ISSUER", ISSUER),
            ("HALOGEN_MCP_IDP_JWKS_URI", JWKS_URI),
            ("HALOGEN_MCP_IDP_ALGORITHMS", "ES256"),
        ])
        .create()
}

/// An organization's identity provider, which signs ID-JAGs with an ES256 key it generated and whose
/// JWK set the HTTP fakes serve.
struct IdentityProvider {
    key: EncodingKey,
    jwk: Jwk,
}

impl IdentityProvider {
    fn new() -> Self {
        let secret = loop {
            let mut bytes = [0_u8; 32];
            getrandom::fill(&mut bytes).unwrap();
            if let Ok(secret) = p256::SecretKey::from_slice(&bytes) {
                break secret;
            }
        };
        let key = EncodingKey::from_ec_der(secret.to_pkcs8_der().unwrap().as_bytes());
        let mut jwk = Jwk::from_encoding_key(&key, Algorithm::ES256).unwrap();
        jwk.common.key_id = Some("forge-2026".to_owned());
        Self { key, jwk }
    }

    /// Serves the identity provider's JWK set, and nothing else.
    fn serve(&self) -> client::HttpFake {
        client::fake()
            .with(JWKS_URI, json!({ "keys": [self.jwk] }))
            .prevent_stray_requests()
    }

    /// An ID-JAG for Claude to act as the subject `sub`, whose email is `email`, with `scope`.
    fn id_jag(&self, jti: &str, sub: &str, email: &str, scope: &str) -> String {
        let mut header = Header::new(Algorithm::ES256);
        header.typ = Some("oauth-id-jag+jwt".to_owned());
        header.kid = self.jwk.common.key_id.clone();
        let now = laravel::now().timestamp().as_second();
        let claims = json!({
            "jti": jti,
            "iss": ISSUER,
            "sub": sub,
            "email": email,
            "aud": AUTHORIZATION_SERVER,
            "resource": MCP,
            "client_id": CLAUDE,
            "exp": now + 300,
            "iat": now,
            "scope": scope,
        });
        jsonwebtoken::encode(&header, &claims, &self.key).unwrap()
    }
}

/// The links between the identity provider's users and The Forge's, kept in the cache for the test
/// in place of the OAuth store's table.
struct Links;

fn link_key(identity: &EnterpriseIdentity) -> String {
    format!(
        "enterprise-link:{}|{:?}|{}",
        identity.issuer, identity.tenant, identity.subject
    )
}

impl EnterpriseIdentityStore<User> for Links {
    async fn find(identity: &EnterpriseIdentity) -> laravel::Result<Option<User>> {
        match cache::get::<i64>(&link_key(identity)).await? {
            Some(id) => User::find(id).await,
            None => Ok(None),
        }
    }

    async fn find_verified(email: &str) -> laravel::Result<Option<User>> {
        Ok(User::first_where(User::email.eq(email))
            .await?
            .filter(|user| user.email_verified_at.is_some()))
    }

    async fn link(identity: &EnterpriseIdentity, user: &User) -> laravel::Result<()> {
        cache::put(&link_key(identity), user.id, 1.day()).await
    }
}

/// Presents `assertion` as Claude at the admin panel's token endpoint.
async fn present(assertion: &str) -> laravel::Result<Result<EnterpriseGrant<User>, Refusal>> {
    let request = AssertionRequest {
        assertion,
        client_id: CLAUDE,
        issuer: AUTHORIZATION_SERVER,
        resource: MCP,
    };
    exchange(
        &admin::panel(),
        &EnterpriseIdentities::of::<Links>(),
        &request,
        "10.0.4.1",
    )
    .await
}

#[laravel::test(app = with_identity_provider)]
async fn the_identity_provider_s_grant_signs_staff_in_by_their_verified_email_then_by_subject(
    _app: Application,
) -> laravel::Result<()> {
    let events = event::fake();
    let idp = IdentityProvider::new();
    let http = idp.serve();
    let minh = staff(Role::Editor).await?;

    let granted = present(&idp.id_jag("1", "00u-minh", &minh.email, "read write:posts openid"))
        .await?
        .unwrap();
    assert_eq!(granted.user.id, minh.id);
    assert_eq!(granted.client_id, CLAUDE);
    assert_eq!(granted.grant.to_string(), "read write:posts");
    assert_eq!(granted.resource, MCP);
    assert_security_event::<AiClientAuthorized>(&events, |event| {
        event.actor == json!(minh.id) && event.client == CLAUDE && event.issuer.as_deref() == Some(ISSUER)
    });

    // The subject stays linked to Minh when the identity provider changes his address.
    let renamed = present(&idp.id_jag("2", "00u-minh", "minh.nguyen@forge.example", "read"))
        .await?
        .unwrap();
    assert_eq!(renamed.user.id, minh.id);
    http.assert_sent_count(1);
    Ok(())
}

#[laravel::test(app = with_identity_provider)]
async fn a_subject_that_matches_no_verified_user_is_refused_and_never_created(
    _app: Application,
) -> laravel::Result<()> {
    let events = event::fake();
    let idp = IdentityProvider::new();
    let _http = idp.serve();
    let unverified = User::factory().role(Role::Contributor).unverified().create().await?;
    let users = User::query().count().await?;

    for (jti, email) in [("1", "stranger@forge.example"), ("2", unverified.email.as_str())] {
        let refusal = present(&idp.id_jag(jti, &format!("00u-{jti}"), email, "read"))
            .await?
            .unwrap_err();
        assert_eq!(refusal.error, RefusalError::AccessDenied);
    }
    assert_eq!(User::query().count().await?, users);
    assert_security_event::<AiGrantRefused>(&events, |event| {
        event.issuer.as_deref() == Some(ISSUER)
            && event.client == CLAUDE
            && event.reason == "the assertion's subject matches no user"
            && event.ip == "10.0.4.1"
    });
    events.assert_not_dispatched::<AiClientAuthorized>();
    Ok(())
}

#[laravel::test(app = with_identity_provider)]
async fn an_id_jag_is_accepted_once_and_only_from_the_trusted_identity_provider(
    _app: Application,
) -> laravel::Result<()> {
    let events = event::fake();
    let idp = IdentityProvider::new();
    let _http = idp.serve();
    let linh = staff(Role::Admin).await?;

    let assertion = idp.id_jag("1", "00u-linh", &linh.email, "read");
    assert!(present(&assertion).await?.is_ok());
    let replay = present(&assertion).await?.unwrap_err();
    assert_eq!(
        (replay.error, replay.reason.as_str()),
        (RefusalError::InvalidGrant, "the assertion was already used")
    );

    let impostor = IdentityProvider::new().id_jag("2", "00u-linh", &linh.email, "read delete actions");
    let refusal = present(&impostor).await?.unwrap_err();
    assert_eq!(refusal.error, RefusalError::InvalidGrant);
    assert_security_event::<AiGrantRefused>(&events, |event| {
        event.reason == "no key of the issuer's verifies the assertion"
    });
    Ok(())
}

#[laravel::test]
async fn the_grant_is_off_without_an_identity_provider(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let idp = IdentityProvider::new();
    let bao = staff(Role::Contributor).await?;

    let refusal = present(&idp.id_jag("1", "00u-bao", &bao.email, "read"))
        .await?
        .unwrap_err();
    assert_eq!(refusal.error, RefusalError::UnsupportedGrantType);
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = with_identity_provider)]
async fn an_id_jag_for_another_client_is_refused(_app: Application) -> laravel::Result<()> {
    let idp = IdentityProvider::new();
    let _http = idp.serve();
    let dung = staff(Role::Viewer).await?;
    let assertion = idp.id_jag("1", "00u-dung", &dung.email, "read");

    let request = AssertionRequest {
        assertion: &assertion,
        client_id: "https://evil.example/client.json",
        issuer: AUTHORIZATION_SERVER,
        resource: MCP,
    };
    let refusal = exchange(
        &admin::panel(),
        &EnterpriseIdentities::of::<Links>(),
        &request,
        "10.0.4.1",
    )
    .await?
    .unwrap_err();
    assert_eq!(refusal.reason, "the assertion is for another client");
    Ok(())
}
