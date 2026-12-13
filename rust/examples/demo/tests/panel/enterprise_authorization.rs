//! Enterprise-managed authorization, which The Forge doesn't place: its staff and freelancers sign in
//! with their own passwords or GitHub, and no workforce identity provider decides which AI clients
//! the newsroom may use. These tests turn it on for their own application through its config section,
//! with a fixture identity provider whose JWK set the HTTP fakes serve, beside Claude's metadata
//! document, and exchange its ID-JAGs for the seeded staff, through the OAuth store's links and at the
//! panel's token endpoint.

use app::admin;
use app::admin::profile::ProfilePage;
use app::models::{OauthClient, Role, User};
use halogen::ai::oauth::OauthStore;
use halogen::ai::oauth::enterprise::{
    AssertionRequest, EnterpriseGrant, EnterpriseIdentities, JWT_BEARER, Refusal, RefusalError, exchange,
};
use halogen::events::{AiClientAuthorized, AiGrantRefused};
use halogen::mcp::Tool;
use halogen::testing::McpResponse;
use halogen::testing::prelude::*;
use jsonwebtoken::jwk::Jwk;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use laravel::event;
use laravel::http::client;
use laravel::testing::prelude::*;
use p256::pkcs8::EncodePrivateKey;

use crate::support::{ActingAsStaff, forge, staff};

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

    /// Serves the identity provider's JWK set and Claude's metadata document, and nothing else.
    fn serve(&self) -> client::HttpFake {
        let claude = json!({
            "client_id": CLAUDE,
            "client_name": "Claude",
            "client_uri": "https://claude.ai",
            "redirect_uris": ["https://claude.ai/api/mcp/auth_callback"],
            "grant_types": ["authorization_code", "refresh_token", JWT_BEARER],
            "token_endpoint_auth_method": "none",
        });
        client::fake()
            .with(JWKS_URI, json!({ "keys": [self.jwk] }))
            .with(CLAUDE, claude)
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
        &EnterpriseIdentities::of::<OauthClient>(),
        &request,
        "10.0.4.1",
    )
    .await
}

/// Lists the MCP server's tools as `user`'s client with `token`.
async fn call(app: &Application, user: &User, token: &str) -> McpResponse {
    app.halogen().mcp(user).token(token).call("tools/list", json!({})).await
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
        &EnterpriseIdentities::of::<OauthClient>(),
        &request,
        "10.0.4.1",
    )
    .await?
    .unwrap_err();
    assert_eq!(refusal.reason, "the assertion is for another client");
    Ok(())
}

#[laravel::test(app = with_identity_provider)]
async fn claude_s_first_id_jag_at_the_token_endpoint_connects_it_until_minh_revokes_it(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let idp = IdentityProvider::new();
    let _http = idp.serve();
    let minh = staff(Role::Editor).await?;
    assert!(<OauthClient as OauthStore<User>>::client(CLAUDE).await?.is_none());

    // Claude has never been to the consent page: the token endpoint reads its metadata document.
    let tokens = app
        .post("/admin/oauth/token")
        .form(json!({
            "grant_type": JWT_BEARER,
            "client_id": CLAUDE,
            "assertion": idp.id_jag("1", "00u-minh", &minh.email, "read write:posts"),
        }))
        .await;
    tokens
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json_path("token_type", "Bearer")
        .assert_json_path("scope", "read write:posts");
    let tokens = tokens.json();
    assert!(
        tokens.get("refresh_token").is_none(),
        "the client asks the IdP again instead"
    );
    let access_token = tokens["access_token"].as_str().unwrap();
    app.halogen()
        .mcp(&minh)
        .token(access_token)
        .tools()
        .await
        .assert_listed([
            Tool::DescribeResources,
            Tool::ListRecords,
            Tool::GetRecord,
            Tool::SearchRecords,
        ]);

    // Minh's profile lists the connection, marked with the identity provider, and Revoke stops it.
    let access = app
        .halogen()
        .tenant(&forge)
        .page::<ProfilePage>()
        .acting_as_staff(&minh)
        .await
        .assert_halogen()
        .ai_access()
        .expect("the profile shows the AI access");
    let claude = access.clients.first().expect("the profile lists Claude");
    assert_eq!(claude.name, "Claude");
    assert_eq!(claude.issuer.as_deref(), Some(ISSUER));
    app.delete(format!("{}/{}", access.clients_url.unwrap(), claude.id))
        .acting_as_staff(&minh)
        .from("http://localhost/admin/forge/profile")
        .await
        .assert_redirect_back();
    call(&app, &minh, access_token).await.assert_status(401);
    Ok(())
}
