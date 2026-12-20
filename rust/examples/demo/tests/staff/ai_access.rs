//! The staff's AI access: the personal access tokens with which their AI clients work in the newsroom
//! as them, which each creates and revokes on their profile, over the resources that open to AI
//! clients, and which an admin revokes from a colleague's Staff page.

use app::admin::profile::ProfilePage;
use app::admin::resources::{PostResource, StaffResource};
use app::models::{AccessToken, Role, User};
use halogen::ai::{AccessTokens, Scope};
use halogen::events::{AccessTokenCreated, AccessTokenRevoked};
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::support::{forge, staff};

/// Where the profile's New token posts, and its Revoke deletes, under The Forge.
const TOKENS: &str = "/admin/forge/access-tokens";

/// New token's answer for a read token named `name` over `resources`, for a month.
fn read_token(name: &str, resources: &[&str]) -> Value {
    json!({ "name": name, "scopes": ["read"], "resources": resources, "expiresInDays": 30 })
}

#[laravel::test]
async fn an_editor_creates_a_read_token_for_posts_and_comments_that_shows_once(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let events = event::fake();

    let created = app
        .post(TOKENS)
        .acting_as_past_challenge(&editor)
        .with_password_confirmed(&editor)
        .json(read_token("Claude Code", &["posts", "comments"]))
        .await;
    created.assert_ok().assert_header("cache-control", "no-store");
    let body = created.json();
    let plain_text = body["plainText"].as_str().expect("the token's plain text").to_owned();
    assert!(plain_text.starts_with("halogen_"), "{plain_text}");
    assert_eq!(
        body["token"]["grant"],
        json!({ "scopes": ["read"], "resources": ["Posts", "Comments"] })
    );
    assert_eq!(body["mcpUrl"], "http://localhost/admin/forge/mcp");
    assert_security_event::<AccessTokenCreated>(&events, |event| {
        event.actor == json!(editor.id) && event.name == "Claude Code"
    });

    // The table holds the token's hash alone, and the profile lists it without its plain text.
    let stored = AccessToken::query()
        .filter(AccessToken::user_id.eq(editor.id))
        .first_or_fail()
        .await?;
    assert_eq!(stored.token_hash.len(), 64);
    assert!(!plain_text.contains(&stored.token_hash));
    let profile = app
        .halogen()
        .tenant(&forge)
        .page::<ProfilePage>()
        .acting_as_past_challenge(&editor)
        .await;
    assert!(!profile.text().contains(&plain_text));
    let access = profile
        .assert_halogen()
        .ai_access()
        .expect("the profile shows the AI access");
    assert_eq!(access.tokens.len(), 1);
    assert_eq!(access.tokens[0].name, "Claude Code");
    assert_eq!(access.tokens[0].last_used_at, None);

    // Its first call, which the MCP server's guard authenticates, shows as its last use.
    let (user, _) = AccessTokens::<User>::of::<AccessToken>()
        .authenticate(&app::admin::panel(), &plain_text)
        .await?
        .expect("the token authenticates");
    assert_eq!(user.id, editor.id);
    let access = app
        .halogen()
        .tenant(&forge)
        .page::<ProfilePage>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .ai_access()
        .expect("the profile shows the AI access");
    assert!(access.tokens[0].last_used_at.is_some());
    Ok(())
}

#[laravel::test]
async fn a_new_token_waits_for_a_recent_confirmation_and_opens_again_after_it(app: Application) -> laravel::Result<()> {
    forge().await?;
    let editor = staff(Role::Editor).await?;

    let response = app
        .post(TOKENS)
        .acting_as_past_challenge(&editor)
        .from("http://localhost/admin/forge/profile")
        .json(read_token("Claude Code", &[]))
        .await;
    response.assert_status(423).assert_session_has(
        "halogen.password_confirmation.return",
        "http://localhost/admin/forge/profile?new_token=1",
    );
    assert_eq!(AccessToken::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_viewer_is_offered_read_alone_and_a_forged_write_is_refused(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;

    let access = app
        .halogen()
        .tenant(&forge)
        .page::<ProfilePage>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen()
        .ai_access()
        .expect("the profile shows the AI access");
    let offer = access.new_token.expect("the profile offers New token");
    assert_eq!(offer.scopes, ["read"]);
    assert_eq!(offer.expires_in_days, [7, 30, 90]);
    assert!(offer.resources.iter().any(|resource| resource.value == "posts"));

    let forged = app
        .post(TOKENS)
        .acting_as_past_challenge(&viewer)
        .with_password_confirmed(&viewer)
        .json(json!({ "name": "Script", "scopes": ["read", "write"], "resources": [], "expiresInDays": 30 }))
        .await;
    forged.assert_status(422);
    assert!(forged.json()["errors"]["scopes"].is_array(), "{}", forged.text());

    // Nor does a token outlive the panel's lifetimes, or cover a resource that the user can't open.
    app.post(TOKENS)
        .acting_as_past_challenge(&viewer)
        .with_password_confirmed(&viewer)
        .json(json!({ "name": "Script", "scopes": ["read"], "resources": [], "expiresInDays": 365 }))
        .await
        .assert_status(422);
    app.post(TOKENS)
        .acting_as_past_challenge(&viewer)
        .with_password_confirmed(&viewer)
        .json(read_token("Script", &["settings"]))
        .await
        .assert_status(422);
    assert_eq!(AccessToken::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn new_token_leaves_out_the_subscribers_whose_data_stays_out_of_ai_clients(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;

    let offer = app
        .halogen()
        .tenant(&forge)
        .page::<ProfilePage>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .ai_access()
        .expect("the profile shows the AI access")
        .new_token
        .expect("the profile offers New token");
    // The comments open their reads, updates, deletes and two bulk actions to AI clients.
    assert_eq!(offer.scopes, ["read", "write", "delete", "actions"]);
    assert!(offer.resources.iter().any(|resource| resource.value == "comments"));
    assert!(!offer.resources.iter().any(|resource| resource.value == "subscribers"));

    app.post(TOKENS)
        .acting_as_past_challenge(&moderator)
        .with_password_confirmed(&moderator)
        .json(read_token("Script", &["subscribers"]))
        .await
        .assert_status(422);
    assert_eq!(AccessToken::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn staff_revoke_their_own_tokens_and_no_one_else_s(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let events = event::fake();
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    app.halogen()
        .tenant(&forge)
        .access_token(&author)
        .scopes([Scope::Read])
        .create()
        .await?;
    let theirs = AccessToken::query().first_or_fail().await?;

    // A colleague's token is no token of theirs.
    app.delete(format!("{TOKENS}/{}", theirs.id))
        .acting_as_past_challenge(&editor)
        .from("http://localhost/admin/forge/profile")
        .await
        .assert_not_found();

    let revoked = app
        .delete(format!("{TOKENS}/{}", theirs.id))
        .acting_as_past_challenge(&author)
        .from("http://localhost/admin/forge/profile")
        .await;
    revoked.assert_redirect_back();
    assert!(AccessToken::find_or_fail(theirs.id).await?.revoked_at.is_some());
    assert_security_event::<AccessTokenRevoked>(&events, |event| {
        event.actor == json!(author.id) && event.user == json!(author.id) && event.token == theirs.id.to_string()
    });
    Ok(())
}

#[laravel::test]
async fn an_admin_revokes_a_contributor_s_forgotten_token_from_his_staff_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let contributor = staff(Role::Contributor).await?;
    let events = event::fake();
    let plain_text = app
        .halogen()
        .tenant(&forge)
        .access_token(&contributor)
        .name("Old laptop script")
        .scopes([Scope::Read, Scope::Write])
        .only::<PostResource>()
        .expires_in(90.days())
        .create()
        .await?;
    let token = AccessToken::query().first_or_fail().await?;

    // His Staff page shows an admin his tokens, which New token is no place to add to.
    let access = app
        .halogen()
        .tenant(&forge)
        .show::<StaffResource>(contributor.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .ai_access()
        .expect("the Staff page shows his AI access");
    assert_eq!(access.tokens[0].name, "Old laptop script");
    assert_eq!(access.tokens[0].grant.resources, Some(vec!["Posts".to_owned()]));
    assert!(access.new_token.is_none());
    let url = format!("{}/{}", access.tokens_url.unwrap(), token.id);
    assert_eq!(
        url,
        format!(
            "http://localhost/admin/forge/staff/{}/access-tokens/{}",
            contributor.id, token.id
        )
    );

    // An editor sees none of it and revokes nothing.
    app.halogen()
        .tenant(&forge)
        .show::<StaffResource>(contributor.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .missing("aiAccess.tokens");
    app.delete(&url)
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();

    app.delete(&url)
        .acting_as_past_challenge(&admin)
        .from(&format!("http://localhost/admin/forge/staff/{}", contributor.id))
        .await
        .assert_redirect_back();
    assert!(AccessToken::find_or_fail(token.id).await?.revoked_at.is_some());
    assert_security_event::<AccessTokenRevoked>(&events, |event| {
        event.actor == json!(admin.id) && event.user == json!(contributor.id)
    });
    // The token stops at its next request.
    assert!(
        AccessTokens::<User>::of::<AccessToken>()
            .authenticate(&app::admin::panel(), &plain_text)
            .await?
            .is_err()
    );
    Ok(())
}

/// A token that the 0.5 upgrade gives to no panel works nowhere, and its challenge tells its client why.
#[laravel::test]
async fn a_token_without_a_panel_is_refused_with_why(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let plain_text = app.halogen().tenant(&forge).access_token(&editor).create().await?;
    AccessToken::query()
        .filter(AccessToken::user_id.eq(editor.id))
        .update()
        .panel(String::new())
        .await?;

    let why = "The token was issued before tokens belonged to a panel, and no panel accepts it: create a new one.";
    let challenge = |server: &str| {
        format!(
            "Bearer resource_metadata=\"http://localhost/.well-known/oauth-protected-resource/admin/forge/{server}\", \
             scope=\"read\", error=\"invalid_token\", error_description=\"{why}\""
        )
    };
    app.post("/admin/forge/mcp")
        .token(&plain_text)
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }))
        .await
        .assert_status(401)
        .assert_header("www-authenticate", challenge("mcp").as_str());
    app.get("/admin/forge/api/posts")
        .token(&plain_text)
        .await
        .assert_status(401)
        .assert_header("www-authenticate", challenge("api").as_str())
        .assert_json_path("detail", why);
    Ok(())
}
