//! Enterprise-managed authorization, which The Forge doesn't place: its staff and freelancers sign in
//! with their own passwords or GitHub, and no workforce identity provider decides which AI clients
//! the newsroom may use. These tests turn it on for their own application through its config section,
//! with a fixture identity provider whose JWK set the HTTP fakes serve, beside Claude's metadata
//! document, and exchange its ID-JAGs for the seeded staff, through the OAuth store's links and at the
//! panel's token endpoint. A provider without its keys, or with a shared secret, stops the boot.

use app::admin;
use app::admin::profile::ProfilePage;
use app::models::{OauthClient, Role, User};
use halogen::ai::Tool;
use halogen::ai::oauth::enterprise::{
    AssertionRequest, EnterpriseGrant, EnterpriseIdentities, JWT_BEARER, Refusal, RefusalError, exchange,
};
use halogen::events::{AiClientAuthorized, AiGrantRefused};
use halogen::store::OauthStore;
use halogen::testing::prelude::*;
use halogen::testing::{FakeIdentityProvider, McpResponse, assert_security_event};
use laravel::event;
use laravel::foundation::{ApplicationBuilder, Providers};
use laravel::http::client;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use crate::support::{forge, staff};

const ISSUER: &str = "https://forge.okta.example";
const JWKS_URI: &str = "https://forge.okta.example/oauth2/v1/keys";
const AUTHORIZATION_SERVER: &str = "http://localhost/admin";
const MCP: &str = "http://localhost/admin/mcp";
const CLAUDE: &str = "https://claude.ai/oauth/mcp-oauth-client-metadata";

/// The application with enterprise-managed authorization on, trusting the fixture identity provider.
fn with_identity_provider() -> Application {
    trusting(app::testing::configure()).create()
}

fn trusting(builder: ApplicationBuilder) -> ApplicationBuilder {
    builder.with_envs([
        ("HALOGEN_MCP_IDP_ISSUER", ISSUER),
        ("HALOGEN_MCP_IDP_JWKS_URI", JWKS_URI),
        ("HALOGEN_MCP_IDP_ALGORITHMS", "ES256"),
    ])
}

/// The newsroom's identity provider, which signs ID-JAGs with a key it generated.
fn identity_provider() -> FakeIdentityProvider {
    FakeIdentityProvider::new(ISSUER, "forge-2026")
}

/// Serves `idp`'s JWK set and Claude's metadata document, and nothing else.
fn serve(idp: &FakeIdentityProvider) -> client::HttpFake {
    let claude = json!({
        "client_id": CLAUDE,
        "client_name": "Claude",
        "client_uri": "https://claude.ai",
        "redirect_uris": ["https://claude.ai/api/mcp/auth_callback"],
        "grant_types": ["authorization_code", "refresh_token", JWT_BEARER],
        "token_endpoint_auth_method": "none",
    });
    client::fake()
        .with(JWKS_URI, idp.jwk_set())
        .with(CLAUDE, claude)
        .prevent_stray_requests()
}

/// An ID-JAG of `idp` for Claude to act as the subject `sub`, whose email is `email`, with `scope`.
fn id_jag(idp: &FakeIdentityProvider, jti: &str, sub: &str, email: &str, scope: &str) -> String {
    let now = laravel::now().timestamp().as_second();
    idp.id_jag(json!({
        "jti": jti,
        "sub": sub,
        "email": email,
        "email_verified": true,
        "aud": AUTHORIZATION_SERVER,
        "resource": MCP,
        "client_id": CLAUDE,
        "exp": now + 300,
        "iat": now,
        "scope": scope,
    }))
}

/// Presents `assertion` as Claude at the admin panel's token endpoint.
async fn present(assertion: &str) -> laravel::Result<Result<EnterpriseGrant<User>, Refusal>> {
    let request = AssertionRequest {
        assertion,
        client_id: CLAUDE,
        client_name: "Claude",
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

/// Lists the tools of The Forge's MCP server as `user`'s client with `token`.
async fn call(app: &Application, user: &User, token: &str) -> McpResponse {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .mcp(user)
        .token(token)
        .call("tools/list", json!({}))
        .await
}

#[laravel::test(app = with_identity_provider)]
async fn the_identity_provider_s_grant_signs_staff_in_by_their_verified_email_then_by_subject(
    _app: Application,
) -> laravel::Result<()> {
    let events = event::fake();
    let idp = identity_provider();
    let http = serve(&idp);
    let minh = staff(Role::Editor).await?;

    let granted = present(&id_jag(&idp, "1", "00u-minh", &minh.email, "read write:posts openid"))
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
    let renamed = present(&id_jag(&idp, "2", "00u-minh", "minh.nguyen@forge.example", "read"))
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
    let idp = identity_provider();
    let _http = serve(&idp);
    let unverified = User::factory().role(Role::Contributor).unverified().create().await?;
    let minh = staff(Role::Editor).await?;
    let users = User::query().count().await?;

    for (jti, email) in [("1", "stranger@forge.example"), ("2", unverified.email.as_str())] {
        let refusal = present(&id_jag(&idp, jti, &format!("00u-{jti}"), email, "read"))
            .await?
            .unwrap_err();
        assert_eq!(refusal.error, RefusalError::AccessDenied);
    }
    // A verified staff member's address, which the provider doesn't say it verified, may be anyone's.
    let now = laravel::now().timestamp().as_second();
    let unattested = idp.id_jag(json!({
        "jti": "3",
        "sub": "00u-3",
        "email": minh.email,
        "email_verified": false,
        "aud": AUTHORIZATION_SERVER,
        "resource": MCP,
        "client_id": CLAUDE,
        "exp": now + 300,
        "iat": now,
        "scope": "read",
    }));
    assert_eq!(
        present(&unattested).await?.unwrap_err().error,
        RefusalError::AccessDenied
    );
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

/// Without an identity provider, the token endpoint reads no client's metadata document for a request
/// that anyone may send.
#[laravel::test]
async fn a_token_endpoint_without_an_identity_provider_reads_no_client_s_document(
    app: Application,
) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            CLAUDE,
            json!({
                "client_id": CLAUDE,
                "client_name": "Claude",
                "redirect_uris": ["https://claude.ai/api/mcp/auth_callback"],
                "token_endpoint_auth_method": "none",
            }),
        )
        .prevent_stray_requests();

    app.post("/admin/oauth/token")
        .form(json!({ "grant_type": JWT_BEARER, "client_id": CLAUDE, "assertion": "a.a.a" }))
        .await
        .assert_status(401)
        .assert_json_path("error", "invalid_client");
    http.assert_sent_count(0);
    assert!(<OauthClient as OauthStore<User>>::client(CLAUDE).await?.is_none());
    Ok(())
}

#[laravel::test(app = with_identity_provider)]
async fn claude_s_first_id_jag_at_the_token_endpoint_connects_it_until_minh_revokes_it(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let idp = identity_provider();
    let _http = serve(&idp);
    let minh = staff(Role::Editor).await?;
    assert!(<OauthClient as OauthStore<User>>::client(CLAUDE).await?.is_none());

    // Claude has never been to the consent page: the token endpoint reads its metadata document.
    let tokens = app
        .post("/admin/oauth/token")
        .form(json!({
            "grant_type": JWT_BEARER,
            "client_id": CLAUDE,
            "assertion": id_jag(&idp, "1", "00u-minh", &minh.email, "read write:posts"),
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
        .tenant(&forge)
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
        .acting_as_past_challenge(&minh)
        .await
        .assert_halogen()
        .ai_access()
        .expect("the profile shows the AI access");
    let claude = access.clients.first().expect("the profile lists Claude");
    assert_eq!(claude.name, "Claude");
    assert_eq!(claude.servers[0].issuer.as_deref(), Some(ISSUER));
    app.delete(format!("{}/{}", access.clients_url.unwrap(), claude.id))
        .acting_as_past_challenge(&minh)
        .from("http://localhost/admin/forge/profile")
        .await
        .assert_redirect_back();
    call(&app, &minh, access_token).await.assert_status(401);
    Ok(())
}

/// Sends Claude's request to the admin panel's token endpoint, for its MCP server.
async fn token(app: &Application, parameters: &[(&str, &str)]) -> TestResponse {
    let mut form = json!({ "client_id": CLAUDE, "resource": MCP });
    for (name, value) in parameters {
        form[*name] = json!(value);
    }
    app.post("/admin/oauth/token").form(form).await
}

/// The provider's grants differ by session, so one that asks for less ends no other.
#[laravel::test(app = with_identity_provider)]
async fn a_token_of_the_provider_s_holds_what_it_was_issued_for_until_its_hour_ends(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let idp = identity_provider();
    let _http = serve(&idp);
    let minh = staff(Role::Editor).await?;
    let bearer = async |jti: &str, scope: &str| {
        let assertion = id_jag(&idp, jti, "00u-minh", &minh.email, scope);
        let issued = token(&app, &[("grant_type", JWT_BEARER), ("assertion", &assertion)]).await;
        issued
            .assert_ok()
            .assert_json_path("scope", scope)
            .assert_json_path("expires_in", 3600);
        let issued = issued.json();
        assert!(issued.get("refresh_token").is_none());
        issued["access_token"].as_str().unwrap().to_owned()
    };
    let wide = bearer("1", "read write:posts").await;
    let narrow = bearer("2", "read").await;
    let kit = app.halogen();
    let newsroom = kit.tenant(&forge);
    newsroom
        .mcp(&minh)
        .token(&wide)
        .tools()
        .await
        .assert_listed([Tool::GetRecord, Tool::UpdateRecord]);
    newsroom
        .mcp(&minh)
        .token(&narrow)
        .tools()
        .await
        .assert_listed([Tool::GetRecord])
        .assert_not_listed([Tool::UpdateRecord]);
    token(&app, &[("grant_type", "refresh_token"), ("refresh_token", &wide)])
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");

    app.travel(61.minutes());
    for ended in [&wide, &narrow] {
        call(&app, &minh, ended).await.assert_status(401);
    }
    Ok(())
}

#[laravel::test(app = with_identity_provider)]
async fn the_provider_s_grant_never_widens_what_the_user_s_own_tokens_refresh_to(
    app: Application,
) -> laravel::Result<()> {
    const CALLBACK: &str = "https://claude.ai/api/mcp/auth_callback";
    // RFC 7636's example verifier, and its `S256` challenge (appendix B).
    const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
    let idp = identity_provider();
    let _http = serve(&idp);
    let minh = staff(Role::Editor).await?;
    let provide = async |jti: &str| {
        let assertion = id_jag(&idp, jti, "00u-minh", &minh.email, "read write:posts");
        let provided = token(&app, &[("grant_type", JWT_BEARER), ("assertion", &assertion)]).await;
        provided.assert_ok().assert_json_path("scope", "read write:posts");
        let provided = provided.json();
        assert!(provided.get("refresh_token").is_none());
        provided["access_token"].as_str().unwrap().to_owned()
    };
    provide("1").await;

    // Minh allows Claude to read, on the consent page, which the provider's grant doesn't answer for them.
    let encoded = |value: &str| value.replace(':', "%3A").replace('/', "%2F");
    let page = app
        .get(format!(
            "/admin/oauth/authorize?response_type=code&client_id={}&redirect_uri={}&code_challenge={CHALLENGE}\
             &code_challenge_method=S256&state=xyz&resource={}&scope=read+write%3Aposts",
            encoded(CLAUDE),
            encoded(CALLBACK),
            encoded(MCP),
        ))
        .acting_as_past_challenge(&minh)
        .await;
    let request = page.assert_ok().assert_inertia().page().props["request"].clone();
    let answer = app
        .post("/admin/oauth/authorize")
        .acting_as_past_challenge(&minh)
        .with_password_confirmed(&minh)
        .with_cookies_from(&page)
        .json(json!({ "request": request, "allow": true, "scopes": ["read"], "resources": [], "tenants": [] }))
        .await;
    let location = answer.assert_status(303).header("location").unwrap();
    let code = location.split_once("code=").unwrap().1.split('&').next().unwrap();
    let own = token(
        &app,
        &[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", CALLBACK),
            ("code_verifier", VERIFIER),
        ],
    )
    .await;
    own.assert_ok().assert_json_path("scope", "read");
    let own = own.json()["refresh_token"].as_str().unwrap().to_owned();

    let provided = provide("2").await;
    let refresh = [("grant_type", "refresh_token"), ("refresh_token", own.as_str())];
    token(&app, &[refresh[0], refresh[1], ("scope", "read write:posts")])
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_scope");
    app.travel(61.minutes());
    call(&app, &minh, &provided).await.assert_status(401);
    token(&app, &refresh)
        .await
        .assert_ok()
        .assert_json_path("scope", "read");
    Ok(())
}

/// The application also answers on the subdomains of `APP_URL`'s host, where another server may be a client of the same
/// identity provider.
#[laravel::test(app = with_identity_provider)]
async fn an_assertion_is_for_the_panel_at_the_application_s_url_whatever_the_request_s_host(
    app: Application,
) -> laravel::Result<()> {
    const OTHER: &str = "http://staging.localhost";
    let idp = identity_provider();
    let _http = serve(&idp);
    let minh = staff(Role::Editor).await?;
    let now = laravel::now().timestamp().as_second();
    let present = async |jti: &str, aud: &str, resource: &str| {
        let assertion = idp.id_jag(json!({
            "jti": jti,
            "sub": "00u-minh",
            "email": minh.email,
            "email_verified": true,
            "aud": aud,
            "resource": resource,
            "client_id": CLAUDE,
            "exp": now + 300,
            "iat": now,
            "scope": "read write",
        }));
        app.post(format!("{OTHER}/admin/oauth/token"))
            .form(json!({ "grant_type": JWT_BEARER, "client_id": CLAUDE, "assertion": assertion }))
            .await
    };
    let (other, other_mcp) = (format!("{OTHER}/admin"), format!("{OTHER}/admin/mcp"));
    for (jti, aud, resource) in [
        ("1", other.as_str(), other_mcp.as_str()),
        ("2", AUTHORIZATION_SERVER, other_mcp.as_str()),
    ] {
        present(jti, aud, resource)
            .await
            .assert_status(400)
            .assert_json_path("error", "invalid_grant");
    }

    // The panel's own assertion works there, for the panel's own server.
    let issued = present("3", AUTHORIZATION_SERVER, MCP).await;
    issued.assert_ok();
    let access_token = issued.json()["access_token"].as_str().unwrap().to_owned();
    call(&app, &minh, &access_token).await.assert_ok();

    // Its metadata offers the grant only where an assertion for that very server works.
    let grants = async |issuer: &str| {
        let root = issuer.trim_end_matches("/admin");
        let metadata = app
            .get(format!("{root}/.well-known/oauth-authorization-server/admin"))
            .await;
        metadata.assert_ok().assert_json_path("issuer", issuer);
        metadata.json()["grant_types_supported"].clone()
    };
    assert_eq!(
        grants(AUTHORIZATION_SERVER).await,
        json!(["authorization_code", "refresh_token", JWT_BEARER])
    );
    assert_eq!(grants(&other).await, json!(["authorization_code", "refresh_token"]));
    Ok(())
}

fn at_a_url_with_a_path() -> Application {
    trusting(app::testing::configure().with_envs([("APP_URL", "HTTP://LocalHost:80/shop")])).create()
}

#[laravel::test(app = at_a_url_with_a_path)]
async fn an_assertion_is_for_the_origin_of_the_application_s_url_however_it_is_written(
    app: Application,
) -> laravel::Result<()> {
    let idp = identity_provider();
    let _http = serve(&idp);
    let minh = staff(Role::Editor).await?;
    app.get("http://localhost/.well-known/oauth-authorization-server/admin")
        .await
        .assert_json_path("issuer", AUTHORIZATION_SERVER)
        .assert_json_path(
            "grant_types_supported",
            json!(["authorization_code", "refresh_token", JWT_BEARER]),
        );
    let issued = app
        .post("http://localhost/admin/oauth/token")
        .form(json!({
            "grant_type": JWT_BEARER,
            "client_id": CLAUDE,
            "assertion": id_jag(&idp, "1", "00u-minh", &minh.email, "read"),
        }))
        .await;
    issued.assert_ok();
    let access_token = issued.json()["access_token"].as_str().unwrap().to_owned();
    // The panel isn't under the URL's path, where the test client would send the call.
    app.post("http://localhost/admin/forge/mcp")
        .token(&access_token)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/list",
            "params": { "_meta": {
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientCapabilities": {},
            } },
        }))
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", "2026-07-28")
        .header("mcp-method", "tools/list")
        .await
        .assert_ok();
    Ok(())
}

fn on_a_domain() -> Application {
    trusting(app::testing::configure().with_envs([("APP_URL", "https://Example.com:8443/shop")]))
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(admin::panel().domain("desk.example.com"));
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = on_a_domain)]
async fn an_assertion_for_a_panel_on_its_domain_takes_its_scheme_and_port_from_the_application_s_url(
    app: Application,
) -> laravel::Result<()> {
    let idp = identity_provider();
    let _http = serve(&idp);
    let minh = staff(Role::Editor).await?;
    let now = laravel::now().timestamp().as_second();
    for (origin, accepted) in [
        ("http://desk.example.com", false),
        ("https://desk.example.com", false),
        ("https://desk.example.com:8443", true),
    ] {
        let assertion = idp.id_jag(json!({
            "jti": origin,
            "sub": "00u-minh",
            "email": minh.email,
            "email_verified": true,
            "aud": format!("{origin}/admin"),
            "client_id": CLAUDE,
            "exp": now + 300,
            "iat": now,
            "scope": "read",
        }));
        app.post("http://desk.example.com/admin/oauth/token")
            .form(json!({ "grant_type": JWT_BEARER, "client_id": CLAUDE, "assertion": assertion }))
            .await
            .assert_status(if accepted { 200 } else { 400 });
    }
    Ok(())
}

#[laravel::test]
async fn an_identity_provider_without_its_keys_or_with_a_shared_secret_stops_the_boot() {
    let refused = async |envs: Vec<(&'static str, &'static str)>| {
        let app = app::testing::configure().with_envs(envs).create();
        app.boot().await.expect_err("the panel boots").to_string()
    };
    let without_keys = refused(vec![("HALOGEN_MCP_IDP_ISSUER", ISSUER)]).await;
    assert!(
        without_keys.contains(
            "- its OAuth server: HALOGEN_MCP_IDP_ISSUER names an identity provider without its keys: set \
             HALOGEN_MCP_IDP_JWKS_URI"
        ),
        "{without_keys}"
    );
    let shared_secret = refused(vec![
        ("HALOGEN_MCP_IDP_ISSUER", ISSUER),
        ("HALOGEN_MCP_IDP_JWKS_URI", JWKS_URI),
        ("HALOGEN_MCP_IDP_ALGORITHMS", "HS256"),
    ])
    .await;
    assert!(
        shared_secret.contains(
            "- its OAuth server: HALOGEN_MCP_IDP_ALGORITHMS names `HS256`, which isn't an asymmetric algorithm such \
             as RS256 or ES256"
        ),
        "{shared_secret}"
    );
}
