//! The newsroom's MCP server, `/admin/mcp`, and its HTTP API, `/admin/{title}/api`, as protected
//! resources, and their OAuth 2.1 server: the challenges and metadata that lead an AI client to the
//! consent page, where Linh Tran (Admin) connects Claude to The Forge and later allows its step-up,
//! the code and refresh token exchanges, a token that works at the server that it was asked for
//! alone, the revocations that stop a client's token at its next call, the client's registered name,
//! which its calls carry as their origin, and the budget that each of a client's users has.

use app::admin::profile::ProfilePage;
use app::admin::resources::PostResource;
use std::time::Duration;

use app::models::{OauthClient, OauthConsent, OauthToken, Publication, Role, User};
use app::policies::AdminPolicy;
use halogen::ai::oauth::{ACCESS_TOKEN_LIFETIME, Consent, OauthTokenRow};
use halogen::ai::{Grant, Mcp, Oauth, Scope, Tool};
use halogen::events::{
    AccessTokenRevoked, AiClientAuthorized, AiClientRevoked, AiScopeElevated, AuthorizationDenied, Origin,
    RecordUpdated,
};
use halogen::schema::props::AiAccessState;
use halogen::store::OauthStore;
use halogen::testing::prelude::*;
use halogen::testing::{McpResponse, app_authentication_code, assert_security_event, assert_write_event};
use halogen::{Panel, PanelId, ability};
use halogen_react::React;
use laravel::auth::ResetPasswordEmail;
use laravel::db::Json;
use laravel::http::client;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{event, mail};
use serde_json::{Value, json};
use tokio::sync::Notify;

use crate::support::{Queries, anvil, draft, forge, names, staff};

const MCP: &str = "http://localhost/admin/mcp";
const FORGE_MCP: &str = "http://localhost/admin/forge/mcp";
const FORGE_API: &str = "http://localhost/admin/forge/api";
const ANVIL_API: &str = "http://localhost/admin/anvil/api";
const ISSUER: &str = "http://localhost/admin";
const ENCODED_ISSUER: &str = "iss=http%3A%2F%2Flocalhost%2Fadmin";
/// Where the MCP host's local helper takes the user back, as Claude Code's does.
const CALLBACK: &str = "http://127.0.0.1:3000/callback";
/// RFC 7636's example verifier, and its `S256` challenge (appendix B).
const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

/// Registers an MCP client that predates metadata documents, and returns its `client_id`.
async fn register(app: &Application) -> String {
    let registered = app
        .post("/admin/oauth/register")
        .json(json!({ "client_name": "Claude", "redirect_uris": [CALLBACK] }))
        .await;
    registered.assert_status(201).assert_header("cache-control", "no-store");
    registered.json()["client_id"].as_str().unwrap().to_owned()
}

fn encoded(value: &str) -> String {
    value.replace(':', "%3A").replace('/', "%2F").replace(' ', "+")
}

/// The authorization request of `client_id` for `scope`, as the MCP host sends the browser to it.
fn authorize_url(client_id: &str, scope: &str) -> String {
    authorize_at(client_id, scope, MCP)
}

/// The same request for the server at `resource`.
fn authorize_at(client_id: &str, scope: &str, resource: &str) -> String {
    format!(
        "/admin/oauth/authorize?response_type=code&client_id={client_id}&redirect_uri={}&code_challenge={CHALLENGE}\
         &code_challenge_method=S256&state=xyz&resource={}&scope={}",
        encoded(CALLBACK),
        encoded(resource),
        encoded(scope),
    )
}

/// The value of `name` in the query of a redirect's location.
fn param(location: &str, name: &str) -> Option<String> {
    let query = location.split_once('?')?.1;
    query
        .split('&')
        .find_map(|pair| pair.strip_prefix(&format!("{name}=")))
        .map(str::to_owned)
}

/// Linh's answer to the consent page of `page`: Allow, with `scopes` left ticked.
async fn allow(app: &Application, linh: &User, page: &TestResponse, scopes: &[&str]) -> TestResponse {
    allow_in(app, linh, page, scopes, &[]).await
}

/// The same answer for the titles whose keys `tenants` lists.
async fn allow_in(
    app: &Application,
    linh: &User,
    page: &TestResponse,
    scopes: &[&str],
    tenants: &[String],
) -> TestResponse {
    let request = page.assert_inertia().page().props["request"]
        .as_str()
        .unwrap()
        .to_owned();
    app.post("/admin/oauth/authorize")
        .acting_as_past_challenge(linh)
        .with_password_confirmed(linh)
        .with_cookies_from(page)
        .json(json!({ "request": request, "allow": true, "scopes": scopes, "resources": [], "tenants": tenants }))
        .await
}

/// The code of an answer that sent the browser back to the client.
fn code_of(answer: &TestResponse) -> String {
    answer.assert_status(303);
    let location = answer.header("location").unwrap();
    assert!(location.starts_with(CALLBACK), "{location}");
    assert_eq!(param(location, "state").as_deref(), Some("xyz"));
    assert!(
        location.contains(ENCODED_ISSUER),
        "every answer names the issuer: {location}"
    );
    param(location, "code").expect("a code")
}

/// A code for `read` of the client, which Linh allows on the consent page the first time, and which
/// her consent answers at once afterwards.
async fn read_code(app: &Application, linh: &User, client_id: &str) -> String {
    let page = app
        .get(authorize_url(client_id, "read"))
        .acting_as_past_challenge(linh)
        .await;
    if page.status().is_redirection() {
        code_of(&page)
    } else {
        code_of(&allow(app, linh, &page, &["read"]).await)
    }
}

/// Exchanges `code` at the token endpoint.
async fn exchange(app: &Application, client_id: &str, code: &str, verifier: &str) -> TestResponse {
    exchange_at(app, client_id, code, verifier, MCP).await
}

/// Exchanges `code` for a token of the server at `resource`.
async fn exchange_at(app: &Application, client_id: &str, code: &str, verifier: &str, resource: &str) -> TestResponse {
    app.post("/admin/oauth/token")
        .form(json!({
            "grant_type": "authorization_code",
            "client_id": client_id,
            "code": code,
            "redirect_uri": CALLBACK,
            "code_verifier": verifier,
            "resource": resource,
        }))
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

/// Registers a client and connects it for `linh` with `scope`, and returns its `client_id` and its
/// token response.
async fn connect(app: &Application, linh: &User, scope: &str) -> (String, Value) {
    let client_id = register(app).await;
    let tokens = connect_to(app, &client_id, linh, scope).await;
    (client_id, tokens)
}

/// Connects the client for `user` with `scope`, and returns its token response.
async fn connect_to(app: &Application, client_id: &str, user: &User, scope: &str) -> Value {
    let page = app
        .get(authorize_url(client_id, scope))
        .acting_as_past_challenge(user)
        .await;
    let scopes: Vec<String> = scope
        .split(' ')
        .map(|scope| scope.split(':').next().unwrap().to_owned())
        .collect();
    let scopes: Vec<&str> = scopes.iter().map(String::as_str).collect();
    let code = code_of(&allow(app, user, &page, &scopes).await);
    let tokens = exchange(app, client_id, &code, VERIFIER).await;
    tokens.assert_ok();
    tokens.json()
}

#[laravel::test]
async fn a_client_without_a_working_credential_gets_the_challenge_never_the_login(
    app: Application,
) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let challenge = |response: &TestResponse| response.header("www-authenticate").unwrap_or_default().to_owned();

    let anonymous = app.post("/admin/mcp").json(json!({})).await;
    anonymous.assert_status(401);
    assert_eq!(
        challenge(&anonymous),
        "Bearer resource_metadata=\"http://localhost/.well-known/oauth-protected-resource/admin/mcp\", scope=\"read\""
    );

    let unknown = call(&app, &editor, "not-a-token").await;
    unknown.assert_status(401);
    assert!(
        challenge(&unknown).ends_with(", error=\"invalid_token\""),
        "{}",
        challenge(&unknown)
    );

    // The panel's session is no credential of the MCP server's.
    app.post("/admin/mcp")
        .acting_as_past_challenge(&editor)
        .json(json!({}))
        .await
        .assert_status(401);

    // A page of another site can't reach the server through a staff member's browser.
    app.post("/admin/mcp")
        .header("origin", "https://evil.test")
        .json(json!({}))
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn the_metadata_leads_a_client_to_the_authorization_server(app: Application) -> laravel::Result<()> {
    let resource = app.get("/.well-known/oauth-protected-resource/admin/mcp").await;
    resource
        .assert_ok()
        .assert_json_path("resource", MCP)
        .assert_json_path("authorization_servers", [ISSUER])
        .assert_json_path("scopes_supported", ["read", "write", "delete", "actions"])
        .assert_json_path("bearer_methods_supported", ["header"]);

    let server = app.get("/.well-known/oauth-authorization-server/admin").await;
    server
        .assert_ok()
        .assert_json_path("issuer", ISSUER)
        .assert_json_path("authorization_endpoint", "http://localhost/admin/oauth/authorize")
        .assert_json_path("token_endpoint", "http://localhost/admin/oauth/token")
        .assert_json_path("revocation_endpoint", "http://localhost/admin/oauth/revoke")
        .assert_json_path("registration_endpoint", "http://localhost/admin/oauth/register")
        .assert_json_path("code_challenge_methods_supported", ["S256"])
        .assert_json_path("response_types_supported", ["code"])
        .assert_json_path("client_id_metadata_document_supported", true)
        .assert_json_path("authorization_response_iss_parameter_supported", true);
    Ok(())
}

#[laravel::test]
async fn linh_connects_claude_without_delete_and_later_allows_its_step_up(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let linh = staff(Role::Admin).await?;
    let client_id = register(&app).await;

    // Claude asks for Read, Write and Delete on Posts.
    let page = app
        .get(authorize_url(&client_id, "read:posts write:posts delete:posts"))
        .acting_as_past_challenge(&linh)
        .await;
    page.assert_ok()
        .assert_header("x-frame-options", "DENY")
        .assert_header("cache-control", "no-store");
    page.assert_halogen()
        .equals("client.name", "Claude")
        .equals("client.host", "127.0.0.1")
        .equals("redirectUri", CALLBACK)
        .has_count("scopes", 3)
        .equals("scopes.2.scope", "delete")
        .equals("selectedResources", ["posts"])
        .equals("isStepUp", false);

    // She unticks Delete.
    let code = code_of(&allow(&app, &linh, &page, &["read", "write"]).await);
    assert_security_event::<AiClientAuthorized>(&events, |event| {
        event.client == client_id && event.grant.to_string() == "read:posts write:posts" && event.issuer.is_none()
    });
    let tokens = exchange(&app, &client_id, &code, VERIFIER).await;
    tokens
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json_path("token_type", "Bearer")
        .assert_json_path("scope", "read:posts write:posts")
        .assert_json_path("expires_in", 3600);
    let access_token = tokens.json()["access_token"].as_str().unwrap().to_owned();
    // The resource server lets the token in, and the server answers from there.
    call(&app, &linh, &access_token).await.assert_ok();

    // A request within what she allowed goes back with a code at once.
    let again = app
        .get(authorize_url(&client_id, "read:posts"))
        .acting_as_past_challenge(&linh)
        .await;
    code_of(&again);

    // Claude's later Publish asks for Actions, and she allows the step-up.
    let step_up = app
        .get(authorize_url(&client_id, "read:posts write:posts actions:posts"))
        .acting_as_past_challenge(&linh)
        .await;
    step_up
        .assert_halogen()
        .equals("isStepUp", true)
        .equals("scopes.0.isGranted", true)
        .equals("scopes.2.scope", "actions")
        .equals("scopes.2.isGranted", false);
    let code = code_of(&allow(&app, &linh, &step_up, &["read", "write", "actions"]).await);
    assert_security_event::<AiScopeElevated>(&events, |event| {
        event.client == client_id && event.added.to_string() == "actions:posts"
    });
    exchange(&app, &client_id, &code, VERIFIER)
        .await
        .assert_ok()
        .assert_json_path("scope", "read:posts write:posts actions:posts");
    Ok(())
}

/// The status of a call of the client's, with `token`, under the title `tenant`.
async fn status_in(app: &Application, linh: &User, token: &str, tenant: &Publication) -> u16 {
    let panel = app.halogen().tenant(tenant);
    panel
        .mcp(linh)
        .token(token)
        .call("tools/list", json!({}))
        .await
        .status()
        .as_u16()
}

async fn api_status_in(app: &Application, user: &User, token: &str, tenant: &Publication) -> u16 {
    let panel = app.halogen().tenant(tenant);
    panel.api(user).token(token).openapi().await.status().as_u16()
}

fn text<'a>(tokens: &'a Value, name: &str) -> &'a str {
    tokens[name].as_str().expect("a token")
}

#[laravel::test]
async fn a_client_that_linh_keeps_in_the_forge_stays_there_as_it_refreshes_and_steps_up(
    app: Application,
) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    // An admin works for every title.
    let linh = staff(Role::Admin).await?;
    let client_id = register(&app).await;
    let (in_forge, in_both) = ([forge.id.to_string()], [forge.id.to_string(), anvil.id.to_string()]);
    let visit = async |scope: &str| {
        app.get(authorize_url(&client_id, scope))
            .acting_as_past_challenge(&linh)
            .await
    };
    let tokens = async |code: String| exchange(&app, &client_id, &code, VERIFIER).await.json();

    let page = visit("read delete").await;
    page.assert_halogen()
        .has_count("tenantOptions", 2)
        .equals("tenantOptions.0.label", "The Anvil")
        .equals("tenantOptions.1.label", "The Forge")
        .missing("selectedTenants");
    let first = tokens(code_of(
        &allow_in(&app, &linh, &page, &["read", "delete"], &in_forge).await,
    ))
    .await;
    assert_eq!(first["scope"], "read delete", "OAuth's scopes name no title");
    assert_eq!(status_in(&app, &linh, text(&first, "access_token"), &forge).await, 200);
    assert_eq!(status_in(&app, &linh, text(&first, "access_token"), &anvil).await, 404);
    // The panel's own URL runs no call, for any credential.
    app.halogen()
        .mcp(&linh)
        .token(text(&first, "access_token"))
        .call("tools/list", json!({}))
        .await
        .assert_status(403);

    // Neither a refresh nor a request within the consent leads out of The Forge.
    let refreshed = app
        .post("/admin/oauth/token")
        .form(json!({
            "grant_type": "refresh_token", "client_id": client_id, "refresh_token": first["refresh_token"],
            "scope": "read", "resource": MCP,
        }))
        .await
        .json();
    let again = tokens(code_of(&visit("read").await)).await;
    for token in [text(&refreshed, "access_token"), text(&again, "access_token")] {
        assert_eq!(status_in(&app, &linh, token, &forge).await, 200);
        assert_eq!(status_in(&app, &linh, token, &anvil).await, 404);
    }

    // The step-up starts in The Forge. Linh lets it into The Anvil too, where Delete, which this page doesn't show, is
    // asked for on its own.
    let page = visit("read write").await;
    page.assert_halogen()
        .equals("isStepUp", true)
        .equals("selectedTenants", in_forge.clone());
    let wider = tokens(code_of(
        &allow_in(&app, &linh, &page, &["read", "write"], &in_both).await,
    ))
    .await;
    assert_eq!(status_in(&app, &linh, text(&wider, "access_token"), &anvil).await, 200);
    let page = visit("read delete").await;
    page.assert_halogen()
        .equals("scopes.1.scope", "delete")
        .equals("scopes.1.isGranted", false);

    // Back in The Forge alone, the client's tokens for both titles stop.
    let narrower = tokens(code_of(&allow_in(&app, &linh, &page, &["read"], &in_forge).await)).await;
    assert_eq!(status_in(&app, &linh, text(&wider, "access_token"), &forge).await, 401);
    assert_eq!(
        status_in(&app, &linh, text(&narrower, "access_token"), &forge).await,
        200
    );
    assert_eq!(
        status_in(&app, &linh, text(&narrower, "access_token"), &anvil).await,
        404
    );
    Ok(())
}

#[laravel::test]
async fn a_consent_that_loses_a_scope_stops_the_tokens_that_hold_it(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let linh = staff(Role::Admin).await?;
    let client_id = register(&app).await;
    let visit = async |scope: &str| {
        app.get(authorize_url(&client_id, scope))
            .acting_as_past_challenge(&linh)
            .await
    };
    let (in_forge, in_both) = ([forge.id.to_string()], [forge.id.to_string(), anvil.id.to_string()]);
    let code = code_of(&allow_in(&app, &linh, &visit("read delete").await, &["read", "delete"], &in_forge).await);
    let first = exchange(&app, &client_id, &code, VERIFIER).await.json();
    assert_eq!(status_in(&app, &linh, text(&first, "access_token"), &forge).await, 200);

    // The answer for further titles leaves Delete, which its page doesn't show, out of the consent.
    code_of(&allow_in(&app, &linh, &visit("read write").await, &["read", "write"], &in_both).await);
    assert_eq!(status_in(&app, &linh, text(&first, "access_token"), &forge).await, 401);
    refresh(&app, &client_id, &first)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");
    Ok(())
}

async fn refresh(app: &Application, client_id: &str, tokens: &Value) -> TestResponse {
    app.post("/admin/oauth/token")
        .form(json!({
            "grant_type": "refresh_token", "client_id": client_id, "refresh_token": tokens["refresh_token"],
            "resource": MCP,
        }))
        .await
}

#[laravel::test]
async fn a_refresh_token_keeps_no_scope_that_the_consent_lacks(app: Application) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let (client_id, tokens) = connect(&app, &linh, "read delete").await;
    let mut consent = OauthConsent::query()
        .filter(OauthConsent::user_id.eq(linh.id))
        .first_or_fail()
        .await?;
    consent.update().scopes(Json("read".parse::<Grant>().unwrap())).await?;

    refresh(&app, &client_id, &tokens)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");
    Ok(())
}

#[laravel::test]
async fn the_consent_page_names_the_host_that_the_code_goes_to(app: Application) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let registered = app
        .post("/admin/oauth/register")
        .json(json!({
            "client_name": "Claude",
            "redirect_uris": ["https://claude.ai/api/mcp/auth_callback", CALLBACK],
        }))
        .await
        .json();
    app.get(authorize_url(text(&registered, "client_id"), "read"))
        .acting_as_past_challenge(&linh)
        .await
        .assert_halogen()
        .equals("client.host", "127.0.0.1")
        .equals("redirectUri", CALLBACK);

    // The profile doesn't know which of them the consent was for, so it names both.
    connect_to(&app, text(&registered, "client_id"), &linh, "read").await;
    let access = profile_access(&app, &linh).await?;
    assert_eq!(access.clients[0].host.as_deref(), Some("claude.ai, 127.0.0.1"));
    Ok(())
}

async fn profile_access(app: &Application, user: &User) -> laravel::Result<AiAccessState> {
    let page = app
        .halogen()
        .tenant(&forge().await?)
        .page::<ProfilePage>()
        .acting_as_past_challenge(user)
        .await;
    Ok(page
        .assert_halogen()
        .ai_access()
        .expect("the profile shows the AI access"))
}

/// The newsroom's desk, a second staff panel that keeps its consents and its tokens in the first one's tables.
struct Desk;

impl PanelId for Desk {
    const ID: &'static str = "desk";
}

fn with_a_desk() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(ability!(AdminPolicy::view_panel))
                    .id::<Desk>()
                    .path("/desk")
                    .renderer::<React>()
                    .oauth::<OauthClient>()
                    .dynamic_client_registration()
                    .mcp(Mcp::new()),
            );
        })
        .create()
}

#[laravel::test(app = with_a_desk)]
async fn a_panel_lists_revokes_and_refreshes_its_own_connections_alone(app: Application) -> laravel::Result<()> {
    const DESK_MCP: &str = "http://localhost/desk/mcp";
    let linh = staff(Role::Admin).await?;
    let (client_id, newsroom) = connect(&app, &linh, "read").await;
    let in_the_forge = app
        .get(authorize_at(&client_id, "read", FORGE_MCP))
        .acting_as_past_challenge(&linh)
        .await;
    let in_the_forge = exchange_at(&app, &client_id, &code_of(&in_the_forge), VERIFIER, FORGE_MCP).await;
    in_the_forge.assert_ok();
    let in_the_forge = in_the_forge.json();

    let client = <OauthClient as OauthStore<User>>::client(&client_id).await?.unwrap();
    let read = || "read".parse::<Grant>().unwrap();
    let consent = Consent {
        resource: DESK_MCP.to_owned(),
        grant: read(),
        issuer: None,
    };
    <OauthClient as OauthStore<User>>::save_consent(&linh, &client.id, consent).await?;
    let desk = Oauth::<User>::of::<OauthClient>()
        .issue(&linh, &client, read(), DESK_MCP, false)
        .await?;
    let desk = serde_json::to_value(&desk)?;
    let desk_status = async || {
        let panel = app.halogen().panel::<Desk>();
        let answer = panel
            .mcp(&linh)
            .token(text(&desk, "access_token"))
            .call("tools/list", json!({}))
            .await;
        answer.status().as_u16()
    };
    assert_eq!(desk_status().await, 200);

    // Neither panel's token endpoint takes the other's refresh token, which works at its own.
    refresh(&app, &client_id, &desk)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant")
        .assert_json_path("error_description", "the refresh token was issued by another panel");
    assert_eq!(desk_status().await, 200);
    app.post("/desk/oauth/token")
        .form(json!({
            "grant_type": "refresh_token",
            "client_id": client_id,
            "refresh_token": text(&newsroom, "refresh_token"),
        }))
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");
    let newsroom = refresh(&app, &client_id, &newsroom).await;
    newsroom.assert_ok();
    let newsroom = newsroom.json();

    let access = profile_access(&app, &linh).await?;
    assert_eq!(access.clients.len(), 1);
    assert_eq!(access.clients[0].servers.len(), 1);
    app.delete(format!("{}/{}", access.clients_url.unwrap(), access.clients[0].id))
        .acting_as_past_challenge(&linh)
        .from("http://localhost/admin/forge/profile")
        .await
        .assert_redirect_back();
    for tokens in [&newsroom, &in_the_forge] {
        call(&app, &linh, text(tokens, "access_token")).await.assert_status(401);
    }
    assert_eq!(desk_status().await, 200);
    let left = Oauth::<User>::of::<OauthClient>().connected_clients(&linh).await?;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].resource, DESK_MCP);
    Ok(())
}

#[laravel::test]
async fn a_code_for_more_titles_than_the_consent_leaves_is_spent_for_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let linh = staff(Role::Admin).await?;
    let client_id = register(&app).await;

    // Linh limits the client before it exchanges the code that she gave it for every title.
    let early = read_code(&app, &linh, &client_id).await;
    let page = app
        .get(authorize_url(&client_id, "read write"))
        .acting_as_past_challenge(&linh)
        .await;
    code_of(&allow_in(&app, &linh, &page, &["read"], &[forge.id.to_string()]).await);
    exchange(&app, &client_id, &early, VERIFIER)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");
    Ok(())
}

#[laravel::test]
async fn an_answer_for_a_title_that_its_editor_doesn_t_work_for_gives_the_client_nothing(
    app: Application,
) -> laravel::Result<()> {
    let anvil = anvil().await?;
    let editor = staff(Role::Editor).await?;
    let client_id = register(&app).await;
    let page = app
        .get(authorize_url(&client_id, "read"))
        .acting_as_past_challenge(&editor)
        .await;
    let answer = allow_in(&app, &editor, &page, &["read"], &[anvil.id.to_string()]).await;
    let location = answer.header("location").unwrap();
    assert_eq!(param(location, "error").as_deref(), Some("access_denied"));
    assert!(param(location, "code").is_none());
    Ok(())
}

#[laravel::test]
async fn a_denied_or_untrusted_request_issues_no_code(app: Application) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let client_id = register(&app).await;

    let page = app
        .get(authorize_url(&client_id, "read"))
        .acting_as_past_challenge(&linh)
        .await;
    let request = page.assert_inertia().page().props["request"]
        .as_str()
        .unwrap()
        .to_owned();
    let denied = app
        .post("/admin/oauth/authorize")
        .acting_as_past_challenge(&linh)
        .with_cookies_from(&page)
        .json(json!({ "request": request, "allow": false }))
        .await;
    denied.assert_status(303);
    let location = denied.header("location").unwrap();
    assert_eq!(param(location, "error").as_deref(), Some("access_denied"));
    assert!(param(location, "code").is_none());
    // The pending request is answered once.
    app.post("/admin/oauth/authorize")
        .acting_as_past_challenge(&linh)
        .with_password_confirmed(&linh)
        .with_cookies_from(&denied)
        .json(json!({ "request": request, "allow": true, "scopes": ["read"] }))
        .await
        .assert_status(400);

    // A redirect URI that the client didn't register never receives the user.
    let foreign = authorize_url(&client_id, "read").replace(&encoded(CALLBACK), &encoded("https://evil.test/callback"));
    let refused = app.get(foreign).acting_as_past_challenge(&linh).await;
    refused.assert_status(400);
    refused.assert_header_missing("location");
    app.get(authorize_url("unknown-client", "read"))
        .acting_as_past_challenge(&linh)
        .await
        .assert_status(400);

    // Any other mistake goes back to the client with its error.
    let without_resource = authorize_url(&client_id, "read").replace(&format!("&resource={}", encoded(MCP)), "");
    let response = app.get(without_resource).acting_as_past_challenge(&linh).await;
    assert_eq!(
        param(response.header("location").unwrap(), "error").as_deref(),
        Some("invalid_target")
    );
    let offline = app
        .get(authorize_url(&client_id, "read offline_access"))
        .acting_as_past_challenge(&linh)
        .await;
    assert_eq!(
        param(offline.header("location").unwrap(), "error").as_deref(),
        Some("invalid_scope")
    );
    Ok(())
}

#[laravel::test]
async fn the_consent_page_offers_the_resources_that_the_mcp_server_opens(app: Application) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let client_id = register(&app).await;

    // The subscribers' addresses stay out of the server, so the page never offers them.
    let page = app
        .get(authorize_url(&client_id, "read"))
        .acting_as_past_challenge(&linh)
        .await;
    let resources = page.assert_inertia().page().props["resources"].clone();
    let slugs: Vec<&str> = resources
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|resource| resource["slug"].as_str())
        .collect();
    assert!(slugs.contains(&"posts") && !slugs.contains(&"subscribers"), "{slugs:?}");
    Ok(())
}

#[laravel::test]
async fn a_client_gets_no_scope_that_the_user_s_role_isn_t_offered_for_a_token(
    app: Application,
) -> laravel::Result<()> {
    let viewer = staff(Role::Viewer).await?;
    let client_id = register(&app).await;

    // A viewer's tokens read alone, and so does a client that they connect, whatever it asks.
    let page = app
        .get(authorize_url(&client_id, "read write delete actions"))
        .acting_as_past_challenge(&viewer)
        .await;
    page.assert_halogen()
        .has_count("scopes", 1)
        .equals("scopes.0.scope", "read");
    let code = code_of(&allow(&app, &viewer, &page, &["read", "write", "delete", "actions"]).await);
    exchange(&app, &client_id, &code, VERIFIER)
        .await
        .assert_ok()
        .assert_json_path("scope", "read");

    // A narrower request goes back with a code at once, and a wider one sees the page again.
    code_of(
        &app.get(authorize_url(&client_id, "read"))
            .acting_as_past_challenge(&viewer)
            .await,
    );
    app.get(authorize_url(&client_id, "read write"))
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen()
        .has_count("scopes", 1);
    Ok(())
}

#[laravel::test]
async fn a_metadata_document_sends_users_back_only_over_https_or_the_loopback_address(
    app: Application,
) -> laravel::Result<()> {
    const FORGED: &str = "https://claude.example/oauth/forged.json";
    const LISTED: &str = "https://claude.example/oauth/client.json";
    const SCRIPT: &str = "javascript:alert(document.cookie)";
    const WEBSITE: &str = "https://claude.example/api/mcp/auth_callback";
    let _http = client::fake()
        .with(
            FORGED,
            json!({
                "client_id": FORGED, "client_name": "Claude", "redirect_uris": [SCRIPT],
                "token_endpoint_auth_method": "none",
            }),
        )
        .with(
            LISTED,
            json!({
                "client_id": LISTED, "client_name": "Claude", "redirect_uris": [WEBSITE],
                "token_endpoint_auth_method": "none",
                "client_uri": "http://claude.example", "logo_uri": "javascript:alert(1)",
            }),
        )
        .prevent_stray_requests();
    let linh = staff(Role::Admin).await?;
    let ask = |client_id: &str, redirect_uri: &str| {
        let url = authorize_url(&encoded(client_id), "read").replace(&encoded(CALLBACK), &encoded(redirect_uri));
        app.get(url).acting_as_past_challenge(&linh)
    };

    // A document that would send the admin to a script in the panel's origin names no client.
    let refused = ask(FORGED, SCRIPT).await;
    refused.assert_status(400);
    refused.assert_header_missing("location");
    assert!(
        OauthClient::query()
            .filter(OauthClient::client_id.eq(FORGED))
            .first()
            .await?
            .is_none()
    );

    // A link that isn't HTTPS stays off the consent page.
    ask(LISTED, WEBSITE)
        .await
        .assert_halogen()
        .equals("redirectUri", WEBSITE)
        .missing("client.clientUri")
        .missing("client.logoUri");
    Ok(())
}

#[laravel::test]
async fn a_document_that_can_t_be_reached_is_logged_with_what_the_network_said(
    app: Application,
) -> laravel::Result<()> {
    const DOCUMENT: &str = "https://claude.example/oauth/client.json";
    let _http = client::fake().with(DOCUMENT, client::failed_connection());
    let linh = staff(Role::Admin).await?;
    let page = app
        .get(authorize_url(&encoded(DOCUMENT), "read"))
        .acting_as_past_challenge(&linh)
        .await;
    page.assert_status(503).assert_reported::<client::Error>();
    page.assert_halogen()
        .equals(
            "description",
            "The panel couldn't read the app's details at claude.example. Try again in a few minutes.",
        )
        .equals(
            "error.message",
            format!("the client's metadata document: `{DOCUMENT}` couldn't be reached"),
        );
    Ok(())
}

#[laravel::test]
async fn the_token_endpoint_counts_a_client_s_budget_once_it_knows_the_client(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let client_id = register(&app).await;
    let ask = |ip: [u8; 4], client_id: &str| {
        app.post("/admin/oauth/token")
            .form(json!({ "client_id": client_id, "grant_type": "refresh_token", "refresh_token": "guess" }))
            .with_ip(ip)
    };
    for i in 0..60 {
        ask([10, 0, 1, i], &client_id)
            .await
            .assert_status(400)
            .assert_json_path("error", "invalid_grant");
    }
    ask([10, 0, 3, 1], &client_id).await.assert_status(429);
    // A made-up client spends no budget and keeps no count, however often it is named.
    for i in 0..61 {
        ask([10, 0, 5, i], "made-up").await.assert_status(401);
    }
    Ok(())
}

#[laravel::test]
async fn a_consent_waits_for_a_confirmation_and_never_comes_from_an_impersonation(
    app: Application,
) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let writer = staff(Role::Author).await?;
    let client_id = register(&app).await;
    let page = app
        .get(authorize_url(&client_id, "read"))
        .acting_as_past_challenge(&linh)
        .await;
    let request = page.assert_inertia().page().props["request"]
        .as_str()
        .unwrap()
        .to_owned();
    let answer = json!({ "request": request, "allow": true, "scopes": ["read"] });

    // The confirm page leads back to the client's whole request.
    let refused = app
        .post("/admin/oauth/authorize")
        .acting_as_past_challenge(&linh)
        .with_cookies_from(&page)
        .header("x-inertia", "true")
        .header(
            "referer",
            format!("http://localhost{}", authorize_url(&client_id, "read")),
        )
        .json(&answer)
        .await;
    refused.assert_redirect_to("/admin/confirm-password");
    let confirmed = app
        .post("/admin/confirm-password")
        .acting_as_past_challenge(&linh)
        .with_cookies_from(&refused)
        .form([("provider", "app"), ("code", &app_authentication_code(&linh))])
        .await;
    let back = confirmed.header("location").unwrap();
    assert!(
        back.contains("/admin/oauth/authorize?") && back.contains(CHALLENGE),
        "{back}"
    );
    let page = app
        .get(back)
        .acting_as_past_challenge(&linh)
        .with_cookies_from(&confirmed)
        .await;
    let request = page.assert_inertia().page().props["request"].clone();
    let allowed = app
        .post("/admin/oauth/authorize")
        .acting_as_past_challenge(&linh)
        .with_cookies_from(&page)
        .json(json!({ "request": request, "allow": true, "scopes": ["read"], "resources": [], "tenants": [] }))
        .await;
    code_of(&allowed);

    app.get(authorize_url(&client_id, "read"))
        .acting_as_past_challenge(&writer)
        .impersonated_by(&linh)
        .await
        .assert_forbidden();
    app.post("/admin/oauth/authorize")
        .acting_as_past_challenge(&writer)
        .impersonated_by(&linh)
        .with_password_confirmed(&writer)
        .json(answer)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_consent_page_is_answered_in_the_session_that_opened_it(app: Application) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let client_id = register(&app).await;
    let page = app
        .get(authorize_url(&client_id, "read"))
        .acting_as_past_challenge(&linh)
        .await;
    let request = page.assert_inertia().page().props["request"]
        .as_str()
        .unwrap()
        .to_owned();

    // The pending request waits outside the session, which each request writes whole as it ends, yet
    // only the browser that opened the page answers it.
    app.post("/admin/oauth/authorize")
        .acting_as_past_challenge(&linh)
        .with_password_confirmed(&linh)
        .json(json!({ "request": request, "allow": true, "scopes": ["read"] }))
        .await
        .assert_status(400);
    code_of(&allow(&app, &linh, &page, &["read"]).await);
    Ok(())
}

#[laravel::test]
async fn a_code_works_once_and_only_with_its_verifier(app: Application) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let client_id = register(&app).await;
    let first = read_code(&app, &linh, &client_id).await;
    exchange(
        &app,
        &client_id,
        &first,
        "a-verifier-that-is-long-enough-but-not-the-right-one-at-all",
    )
    .await
    .assert_status(400)
    .assert_json_path("error", "invalid_grant");

    let second = read_code(&app, &linh, &client_id).await;
    exchange(&app, &client_id, &second, VERIFIER).await.assert_ok();
    exchange(&app, &client_id, &second, VERIFIER)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");

    let other_client = register(&app).await;
    let third = read_code(&app, &linh, &client_id).await;
    exchange(&app, &other_client, &third, VERIFIER)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");

    app.post("/admin/oauth/token")
        .form(json!({ "grant_type": "password", "client_id": client_id, "username": "x", "password": "y" }))
        .await
        .assert_status(400)
        .assert_json_path("error", "unsupported_grant_type");
    app.post("/admin/oauth/token")
        .form(json!({ "grant_type": "client_credentials", "client_id": "unknown-client" }))
        .await
        .assert_status(401)
        .assert_json_path("error", "invalid_client");
    Ok(())
}

#[laravel::test]
async fn a_refresh_token_rotates_and_a_replayed_one_revokes_the_client(app: Application) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let (client_id, tokens) = connect(&app, &linh, "read").await;
    let refresh = |token: &str| {
        app.post("/admin/oauth/token").form(json!({
            "grant_type": "refresh_token",
            "client_id": client_id,
            "refresh_token": token,
            "resource": MCP,
        }))
    };
    let first_refresh = tokens["refresh_token"].as_str().unwrap();

    let rotated = refresh(first_refresh).await;
    rotated.assert_ok().assert_json_path("scope", "read");
    let rotated = rotated.json();
    assert_ne!(rotated["refresh_token"], tokens["refresh_token"]);
    let access_token = rotated["access_token"].as_str().unwrap();
    call(&app, &linh, access_token).await.assert_ok();

    // The old refresh token, used again, is a stolen one: every token of the client stops.
    refresh(first_refresh)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");
    call(&app, &linh, access_token).await.assert_status(401);
    refresh(rotated["refresh_token"].as_str().unwrap())
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");

    // A refresh never widens the grant.
    let (client_id, tokens) = connect(&app, &linh, "read").await;
    app.post("/admin/oauth/token")
        .form(json!({
            "grant_type": "refresh_token",
            "client_id": client_id,
            "refresh_token": tokens["refresh_token"],
            "resource": MCP,
            "scope": "read write",
        }))
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_scope");
    Ok(())
}

#[laravel::test]
async fn a_refresh_token_replayed_while_it_rotates_leaves_no_replacement_active(
    app: Application,
) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let (client_id, tokens) = connect(&app, &linh, "read").await;
    let original = OauthToken::first_where(OauthToken::user_id.eq(linh.id))
        .await?
        .expect("the token that the code gave");
    let rotated = Notify::new();

    // One request rotates the refresh token and holds its transaction open, its replacement stored,
    // while the same refresh token comes again.
    let rotation = laravel::db::transaction(async |_| {
        let replacement = OauthTokenRow {
            client: original.oauth_client_id.to_string(),
            token_hash: "a".repeat(64),
            refresh_token_hash: Some("b".repeat(64)),
            grant: original.scopes.0.clone(),
            resource: MCP.to_owned(),
            expires_at: laravel::now().timestamp() + ACCESS_TOKEN_LIFETIME,
            refresh_expires_at: None,
        };
        let replacement = <OauthClient as OauthStore<User>>::rotate_token(&original.id.to_string(), &linh, replacement)
            .await?
            .expect("the first rotation");
        rotated.notify_one();
        tokio::time::sleep(Duration::from_millis(300)).await;
        Ok(replacement)
    });
    let replay = async {
        rotated.notified().await;
        app.post("/admin/oauth/token")
            .form(json!({
                "grant_type": "refresh_token",
                "client_id": client_id,
                "refresh_token": tokens["refresh_token"],
                "resource": MCP,
            }))
            .await
    };
    let (replacement, replay) = tokio::join!(rotation, replay);

    replay.assert_status(400).assert_json_path("error", "invalid_grant");
    replacement?;
    let replacement = OauthToken::first_where(OauthToken::token_hash.eq("a".repeat(64)))
        .await?
        .expect("the replacement's row");
    assert!(
        replacement.revoked_at.is_some(),
        "the replay revokes the replacement that the rotation stored"
    );
    call(&app, &linh, tokens["access_token"].as_str().unwrap())
        .await
        .assert_status(401);
    Ok(())
}

#[laravel::test]
async fn a_token_issued_for_another_resource_is_refused(app: Application) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let client_id = register(&app).await;
    let client = <OauthClient as OauthStore<User>>::client(&client_id).await?.unwrap();

    let oauth = Oauth::<User>::of::<OauthClient>();
    let foreign = oauth
        .issue(
            &linh,
            &client,
            "read".parse::<Grant>().unwrap(),
            "https://other.test/mcp",
            true,
        )
        .await?;
    let foreign = serde_json::to_value(&foreign)?;
    call(&app, &linh, foreign["access_token"].as_str().unwrap())
        .await
        .assert_status(401);

    let own = oauth
        .issue(&linh, &client, "read".parse::<Grant>().unwrap(), MCP, true)
        .await?;
    let own = serde_json::to_value(&own)?;
    assert!(own.get("refresh_token").is_none());
    call(&app, &linh, own["access_token"].as_str().unwrap())
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn a_token_works_at_the_server_that_the_client_asked_for_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let linh = staff(Role::Admin).await?;
    let client_id = register(&app).await;

    // Linh lets the newsroom's script read through the API of The Forge.
    let page = app
        .get(authorize_at(&client_id, "read", FORGE_API))
        .acting_as_past_challenge(&linh)
        .await;
    page.assert_halogen()
        .equals("server.url", FORGE_API)
        .equals("server.label", "HTTP API of The Forge")
        .equals("isStepUp", false);
    let code = code_of(&allow(&app, &linh, &page, &["read"]).await);
    exchange_at(&app, &client_id, &code, VERIFIER, MCP)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_target");
    // Her consent answers the request again at once.
    let code = code_of(
        &app.get(authorize_at(&client_id, "read", FORGE_API))
            .acting_as_past_challenge(&linh)
            .await,
    );
    let api = exchange_at(&app, &client_id, &code, VERIFIER, FORGE_API).await;
    api.assert_ok();
    let api = text(&api.json(), "access_token").to_owned();
    assert_eq!(api_status_in(&app, &linh, &api, &forge).await, 200);
    call(&app, &linh, &api).await.assert_status(401);
    assert_eq!(status_in(&app, &linh, &api, &forge).await, 401);

    // Her consent to the API opens nothing at the MCP server, which asks for its own, with Read shown as allowed.
    let page = app
        .get(authorize_url(&client_id, "read"))
        .acting_as_past_challenge(&linh)
        .await;
    page.assert_halogen()
        .equals("server.label", "MCP server")
        .equals("isStepUp", true)
        .equals("scopes.0.isGranted", true);
    let mcp = exchange(
        &app,
        &client_id,
        &code_of(&allow(&app, &linh, &page, &["read"]).await),
        VERIFIER,
    )
    .await;
    mcp.assert_ok();
    let mcp = mcp.json();
    call(&app, &linh, text(&mcp, "access_token")).await.assert_ok();
    assert_eq!(status_in(&app, &linh, text(&mcp, "access_token"), &forge).await, 200);
    assert_eq!(
        api_status_in(&app, &linh, text(&mcp, "access_token"), &forge).await,
        401
    );

    // A refresh token stays with its server.
    let refresh = |resource: &str| {
        app.post("/admin/oauth/token").form(json!({
            "grant_type": "refresh_token",
            "client_id": client_id,
            "refresh_token": mcp["refresh_token"],
            "resource": resource,
        }))
    };
    refresh(FORGE_API)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_target");
    let refreshed = refresh(MCP).await;
    refreshed.assert_ok();
    assert_eq!(
        api_status_in(&app, &linh, text(&refreshed.json(), "access_token"), &forge).await,
        401
    );
    Ok(())
}

async fn page_at(app: &Application, linh: &User, client_id: &str, resource: &str) -> TestResponse {
    let page = app
        .get(authorize_at(client_id, "read", resource))
        .acting_as_past_challenge(linh)
        .await;
    page.assert_ok();
    page
}

#[laravel::test]
async fn a_token_for_one_title_s_url_works_in_that_title_alone(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let linh = staff(Role::Admin).await?;
    let client_id = register(&app).await;

    // Linh lets the client into every title, and it asks for The Forge's MCP URL.
    let page = page_at(&app, &linh, &client_id, FORGE_MCP).await;
    page.assert_halogen()
        .equals("server.label", "MCP server of The Forge")
        .has_count("tenantOptions", 2);
    let code = code_of(&allow(&app, &linh, &page, &["read"]).await);
    let tokens = exchange_at(&app, &client_id, &code, VERIFIER, FORGE_MCP).await;
    tokens.assert_ok();
    let token = text(&tokens.json(), "access_token").to_owned();
    assert_eq!(status_in(&app, &linh, &token, &forge).await, 200);
    assert_eq!(status_in(&app, &linh, &token, &anvil).await, 401);
    app.halogen()
        .mcp(&linh)
        .token(&token)
        .call("tools/list", json!({}))
        .await
        .assert_status(401);

    // Her consent answers The Anvil's MCP URL at once.
    let again = app
        .get(authorize_at(&client_id, "read", "http://localhost/admin/anvil/mcp"))
        .acting_as_past_challenge(&linh)
        .await;
    code_of(&again);
    Ok(())
}

#[laravel::test]
async fn a_client_asks_for_no_title_s_url_that_the_user_doesn_t_work_for(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let client_id = register(&app).await;

    // The editor works for The Forge alone.
    let page = app
        .get(authorize_at(&client_id, "read", ANVIL_API))
        .acting_as_past_challenge(&editor)
        .await;
    let location = page.header("location").expect("the answer goes back to the client");
    assert_eq!(param(location, "error").as_deref(), Some("invalid_target"));
    assert!(param(location, "code").is_none());
    Ok(())
}

#[laravel::test]
async fn revoking_a_connection_or_a_token_stops_it_at_the_next_call(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let linh = staff(Role::Admin).await?;
    let events = event::fake();
    let oauth = Oauth::<User>::of::<OauthClient>();

    // Linh revokes Claude from her profile: its consent and its tokens go.
    let (client_id, tokens) = connect(&app, &linh, "read").await;
    let access_token = tokens["access_token"].as_str().unwrap();
    call(&app, &linh, access_token).await.assert_ok();
    let access = app
        .halogen()
        .tenant(&forge)
        .page::<ProfilePage>()
        .acting_as_past_challenge(&linh)
        .await
        .assert_halogen()
        .ai_access()
        .expect("the profile shows the AI access");
    let claude = access.clients.first().expect("the profile lists the client");
    assert_eq!(claude.name, "Claude");
    assert_eq!(claude.host.as_deref(), Some("127.0.0.1"));
    assert_eq!(claude.servers[0].grant.scopes, ["read"]);
    app.delete(format!("{}/{}", access.clients_url.unwrap(), claude.id))
        .acting_as_past_challenge(&linh)
        .from("http://localhost/admin/forge/profile")
        .await
        .assert_redirect_back();
    assert_security_event::<AiClientRevoked>(&events, |event| {
        event.client == client_id && event.actor == json!(linh.id) && event.user == json!(linh.id)
    });
    call(&app, &linh, access_token).await.assert_status(401);
    assert!(oauth.connected_clients(&linh).await?.is_empty());

    // A client revokes its own token (RFC 7009), and an unknown one changes nothing.
    let (client_id, tokens) = connect(&app, &linh, "read").await;
    let access_token = tokens["access_token"].as_str().unwrap();
    for token in [access_token, "unknown-token"] {
        app.post("/admin/oauth/revoke")
            .form(json!({ "client_id": client_id, "token": token }))
            .await
            .assert_ok();
    }
    call(&app, &linh, access_token).await.assert_status(401);
    Ok(())
}

#[laravel::test]
async fn a_password_reset_ends_the_tokens_and_clients_of_its_user_alone(app: Application) -> laravel::Result<()> {
    let (writer, colleague) = (staff(Role::Author).await?, staff(Role::Author).await?);
    let (events, mail) = (event::fake(), mail::fake());
    let (client_id, tokens) = connect(&app, &writer, "read").await;
    let code = read_code(&app, &writer, &client_id).await;
    let (_, theirs) = connect(&app, &colleague, "read").await;
    for (path, name) in [("/admin", "newsroom"), ("/write", "portal")] {
        app.post(format!("{path}/forge/access-tokens"))
            .acting_as_past_challenge(&writer)
            .with_password_confirmed(&writer)
            .json(json!({ "name": name, "scopes": ["read"], "expiresInDays": 30 }))
            .await
            .assert_ok();
    }

    app.post("/admin/forgot-password")
        .json(json!({ "email": writer.email }))
        .await
        .assert_status(302);
    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();
    app.post("/admin/reset-password")
        .json(json!({
            "email": writer.email,
            "token": token,
            "password": "new-password",
            "password_confirmation": "new-password",
        }))
        .await
        .assert_redirect_to("/admin/login");

    call(&app, &writer, text(&tokens, "access_token"))
        .await
        .assert_status(401);
    app.post("/admin/oauth/token")
        .form(json!({
            "grant_type": "refresh_token",
            "client_id": client_id,
            "refresh_token": tokens["refresh_token"],
            "resource": MCP,
        }))
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");
    exchange(&app, &client_id, &code, VERIFIER)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");
    call(&app, &colleague, text(&theirs, "access_token")).await.assert_ok();

    let mut ended: Vec<(String, String)> = events
        .dispatched::<AccessTokenRevoked>()
        .iter()
        .filter(|event| event.actor == json!(writer.id) && event.user == json!(writer.id))
        .map(|event| (event.panel.clone(), event.name.clone()))
        .collect();
    ended.sort();
    assert_eq!(
        ended,
        [("/admin", "newsroom"), ("/write", "portal")].map(|(panel, name)| (panel.to_owned(), name.to_owned()))
    );
    assert_eq!(events.dispatched::<AiClientRevoked>().len(), 1);
    assert_security_event::<AiClientRevoked>(&events, |event| {
        event.panel == "/admin" && event.client == client_id && event.actor == json!(writer.id)
    });
    Ok(())
}

#[laravel::test]
async fn one_query_reads_the_clients_that_linh_connected(app: Application) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let (first, _) = connect(&app, &linh, "read").await;
    let (second, _) = connect(&app, &linh, "read").await;
    let clients = Queries::matching(|sql| names(sql, "halogen_oauth_clients"));

    let connected = Oauth::<User>::of::<OauthClient>().connected_clients(&linh).await?;

    let mut ids: Vec<&str> = connected
        .iter()
        .map(|connected| connected.client.client_id.as_str())
        .collect();
    ids.sort_unstable();
    let mut expected = [first.as_str(), second.as_str()];
    expected.sort_unstable();
    assert_eq!(ids, expected);
    assert_eq!(clients.count(), 1);
    Ok(())
}

#[laravel::test]
async fn a_connected_client_s_calls_carry_its_registered_name(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let moderator = staff(Role::Moderator).await?;
    let (_, tokens) = connect(&app, &moderator, "read").await;
    let access_token = tokens["access_token"].as_str().unwrap();

    // A moderator's role reads no staff list, whichever client asks.
    app.halogen()
        .tenant(&forge().await?)
        .mcp(&moderator)
        .token(access_token)
        .tool(Tool::ListRecords, json!({ "resource": "staff" }))
        .await
        .assert_tool_error("forbidden");
    assert_security_event::<AuthorizationDenied>(&events, |event| {
        event.actor == json!(moderator.id) && matches!(&event.origin, Origin::Mcp { client, .. } if client == "Claude")
    });
    Ok(())
}

#[laravel::test]
async fn a_connected_client_s_writes_through_the_api_carry_its_registered_name(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let linh = staff(Role::Admin).await?;
    let post = draft(&linh, "Rust 1.92 lands").await?;
    let client_id = register(&app).await;
    let page = app
        .get(authorize_at(&client_id, "read write", FORGE_API))
        .acting_as_past_challenge(&linh)
        .await;
    let code = code_of(&allow(&app, &linh, &page, &["read", "write"]).await);
    let tokens = exchange_at(&app, &client_id, &code, VERIFIER, FORGE_API).await;
    tokens.assert_ok();
    let api = app
        .halogen()
        .tenant(&forge)
        .api(&linh)
        .token(text(&tokens.json(), "access_token"));
    let etag = api
        .get::<PostResource>(post.id)
        .await
        .header("etag")
        .expect("the post's ETag")
        .to_owned();

    let events = event::fake();
    api.patch::<PostResource>(post.id, json!({ "seo_title": "Rust 1.92: what changes" }))
        .header("if-match", &etag)
        .await
        .assert_ok();
    // The activity log and the events name the client as the user saw it on the consent page.
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.key == json!(post.id) && matches!(&event.origin, Origin::Api { client, .. } if client == "Claude")
    });
    Ok(())
}

#[laravel::test]
async fn each_user_of_a_shared_client_has_a_budget_of_their_own(app: Application) -> laravel::Result<()> {
    let linh = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let client_id = register(&app).await;
    let linhs = connect_to(&app, &client_id, &linh, "read actions").await;
    let editors = connect_to(&app, &client_id, &editor, "read actions").await;
    let linhs = app
        .halogen()
        .tenant(&forge().await?)
        .mcp(&linh)
        .token(linhs["access_token"].as_str().unwrap());
    let editors = app
        .halogen()
        .tenant(&forge().await?)
        .mcp(&editor)
        .token(editors["access_token"].as_str().unwrap());
    let unknown = json!({ "action": "drop-database" });
    app.freeze_time();

    for _ in 0..30 {
        linhs
            .tool(Tool::RunAction, unknown.clone())
            .await
            .assert_tool_error("not_found");
    }
    linhs
        .tool(Tool::RunAction, unknown.clone())
        .await
        .assert_tool_error("rate_limited");
    editors
        .tool(Tool::RunAction, unknown.clone())
        .await
        .assert_tool_error("not_found");

    // Linh's own access token shares her budget.
    app.halogen()
        .tenant(&forge().await?)
        .mcp(&linh)
        .scopes([Scope::Actions])
        .tool(Tool::RunAction, unknown)
        .await
        .assert_tool_error("rate_limited");
    Ok(())
}
