//! The personal access tokens with which the staff's AI clients work in the newsroom as them: what the
//! table keeps of one, what New token leaves out, and one that belongs to no panel. The cases of `api/` create, use and revoke them.

use app::admin::profile::ProfilePage;
use app::models::{AccessToken, Role};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};

#[laravel::test]
async fn the_table_holds_the_hash_of_a_token_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let plain_text = app.halogen().tenant(&forge).access_token(&editor).create().await?;

    let stored = AccessToken::query().first_or_fail().await?;
    assert_eq!(stored.token_hash.len(), 64);
    assert!(!plain_text.contains(&stored.token_hash));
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
    assert!(offer.resources.iter().any(|resource| resource.value == "comments"));
    assert!(!offer.resources.iter().any(|resource| resource.value == "subscribers"));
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
