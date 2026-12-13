//! The newsroom's HTTP API, `/admin/{title}/api`: what it opens to the newsroom's scripts and what it
//! keeps from them, the challenge to a script without a token, and a title that the token's staff
//! member doesn't work for.

use app::models::Role;
use halogen::ai::Scope;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{anvil, forge, staff};

#[laravel::test]
async fn a_script_without_a_token_gets_the_api_s_challenge(app: Application) -> laravel::Result<()> {
    forge().await?;
    let response = app.get("/admin/forge/api/posts").header("accept", "text/html").await;
    response.assert_problem_status(401).assert_header(
        "www-authenticate",
        "Bearer resource_metadata=\"http://localhost/.well-known/oauth-protected-resource/admin/forge/api\", \
         scope=\"read\"",
    );
    let metadata = app.get("/.well-known/oauth-protected-resource/admin/forge/api").await;
    metadata.assert_ok();
    assert_eq!(metadata.json()["resource"], "http://localhost/admin/forge/api");
    Ok(())
}

#[laravel::test]
async fn the_api_describes_what_the_newsroom_opens_to_its_scripts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;

    let response = app
        .halogen()
        .tenant(&forge)
        .api(&editor)
        .scopes([Scope::Read])
        .openapi()
        .await;
    response.assert_ok();
    let document = response.json();
    assert_eq!(document["openapi"], "3.1.0");
    assert_eq!(document["info"]["title"], "The Forge API");
    assert_eq!(document["servers"][0]["url"], "http://localhost/admin/{tenant}/api");
    let paths = document["paths"].as_object().expect("the API's paths");
    // The weekly digest reads the posts, never what a writer is paid.
    assert!(paths["/posts"]["get"].is_object() && paths["/posts"]["post"].is_null());
    assert!(paths["/posts/{key}"]["get"].is_object() && paths["/posts/{key}"]["patch"].is_null());
    assert!(!document.to_string().contains("\"fee\""));
    // The moderators' sweep approves and flags comments in bulk.
    for action in ["approve-selected", "mark-selected-as-spam"] {
        assert!(
            paths[&format!("/comments/actions/{action}")]["post"].is_object(),
            "{action}"
        );
    }
    // The newsletter's send is queued, and its run is read at its own URL.
    assert!(paths["/issues/actions/send-issue"]["post"]["responses"]["202"].is_object());
    assert!(paths["/runs/{id}"]["get"].is_object());
    // The readers' list stays out of every script's reach.
    assert!(!paths.keys().any(|path| path.starts_with("/subscribers")), "{paths:?}");
    Ok(())
}

#[laravel::test]
async fn a_title_that_the_staff_member_doesn_t_work_for_is_a_404(app: Application) -> laravel::Result<()> {
    let anvil = anvil().await?;
    let editor = staff(Role::Editor).await?;

    app.halogen()
        .tenant(&anvil)
        .api(&editor)
        .openapi()
        .await
        .assert_problem_status(404);
    Ok(())
}

#[laravel::test]
async fn a_path_that_the_api_has_no_route_for_is_a_404_whatever_the_method(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let api = app.halogen().tenant(&forge).api(&editor);

    api.request(laravel::http::Method::GET, "/posts/1/edit")
        .await
        .assert_problem_status(404);
    api.request(laravel::http::Method::PUT, "/posts/1/unknown/path")
        .json(json!({}))
        .await
        .assert_problem_status(404);
    Ok(())
}
