//! What the shared cases can't say of the newsroom's OAuth 2.1 server, whose flows `security/oauth-*` walk: a
//! client's metadata document on another host, the consent's session, two exchanges at once, the budgets of a
//! client and of each of its users, another panel's connections, and the client's registered name in the events.

use std::time::Duration;

use app::admin::profile::ProfilePage;
use app::admin::resources::PostResource;
use app::models::{OauthClient, OauthConsent, OauthToken, Role, User};
use app::policies::AdminPolicy;
use halogen::ai::oauth::{ACCESS_TOKEN_LIFETIME, Consent, OauthTokenRow};
use halogen::ai::{Grant, Mcp, Oauth, Scope, Tool};
use halogen::events::{AccessTokenRevoked, AiClientRevoked, AuthorizationDenied, Origin, RecordUpdated};
use halogen::schema::props::AiAccessState;
use halogen::store::OauthStore;
use halogen::testing::prelude::*;
use halogen::testing::{McpResponse, assert_security_event, assert_write_event};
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

use crate::support::{Queries, draft, forge, names, staff};

const MCP: &str = "http://localhost/admin/mcp";
const FORGE_MCP: &str = "http://localhost/admin/forge/mcp";
const FORGE_API: &str = "http://localhost/admin/forge/api";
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
    let request = page.assert_inertia().page().props["request"]
        .as_str()
        .unwrap()
        .to_owned();
    app.post("/admin/oauth/authorize")
        .acting_as_past_challenge(linh)
        .with_password_confirmed(linh)
        .with_cookies_from(page)
        .json(json!({ "request": request, "allow": true, "scopes": scopes, "resources": [], "tenants": [] }))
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
async fn exchange(app: &Application, client_id: &str, code: &str) -> TestResponse {
    exchange_at(app, client_id, code, MCP).await
}

/// Exchanges `code` for a token of the server at `resource`.
async fn exchange_at(app: &Application, client_id: &str, code: &str, resource: &str) -> TestResponse {
    app.post("/admin/oauth/token")
        .form(json!({
            "grant_type": "authorization_code",
            "client_id": client_id,
            "code": code,
            "redirect_uri": CALLBACK,
            "code_verifier": VERIFIER,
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
    let tokens = exchange(app, client_id, &code).await;
    tokens.assert_ok();
    tokens.json()
}

fn text<'a>(tokens: &'a Value, name: &str) -> &'a str {
    tokens[name].as_str().expect("a token")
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
    let in_the_forge = exchange_at(&app, &client_id, &code_of(&in_the_forge), FORGE_MCP).await;
    in_the_forge.assert_ok();
    let in_the_forge = in_the_forge.json();

    let client = <OauthClient as OauthStore<User>>::client(&client_id).await?.unwrap();
    let read = || "read".parse::<Grant>().unwrap();
    let consent = Consent::new(DESK_MCP, read());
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
        let mut replacement = OauthTokenRow::new(
            original.oauth_client_id.to_string(),
            "a".repeat(64),
            original.scopes.0.clone(),
            MCP,
            laravel::now().timestamp() + ACCESS_TOKEN_LIFETIME,
        );
        replacement.refresh_token_hash = Some("b".repeat(64));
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
    exchange(&app, &client_id, &code)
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
    let tokens = exchange_at(&app, &client_id, &code, FORGE_API).await;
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
