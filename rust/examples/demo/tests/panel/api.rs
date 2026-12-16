//! The newsroom's HTTP API, `/admin/{title}/api`: what it opens to the newsroom's scripts and what it
//! keeps from them, the challenge to a script without a token, a title that the token's staff member
//! doesn't work for, and the paths and methods that it has no route for.

use app::models::Role;
use halogen::ai::Scope;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{anvil, forge, staff};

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
    // The weekly digest reads the posts and the search-engine script rewrites them, never what a writer
    // is paid.
    assert!(paths["/posts"]["get"].is_object() && paths["/posts"]["post"].is_null());
    assert!(paths["/posts/{key}"]["get"].is_object() && paths["/posts/{key}"]["patch"].is_object());
    assert!(paths["/posts/{key}"]["delete"].is_null());
    assert!(!document.to_string().contains("\"fee\""));
    // What the digest reads has the types of the posts' columns. The words are counted by a closure,
    // which may read the fee.
    let schemas = &document["components"]["schemas"];
    let (row, record) = (
        &schemas["posts.row"]["properties"],
        &schemas["posts.record"]["properties"],
    );
    assert_eq!(row["title"], json!({ "type": "string" }));
    assert_eq!(row["user__name"]["type"], json!(["string", "null"]));
    assert_eq!(record["slug"], json!({ "type": "string" }));
    assert!(record["word_count"].is_null(), "{record}");
    // The venue's screen reads a meetup's programme under the meetup alone.
    assert!(paths["/meetups/{parent_key}/agenda-items/{key}"]["get"].is_object());
    assert!(!paths.contains_key("/agenda-items"));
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
async fn the_readers_have_no_route_and_a_path_takes_only_its_methods(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let api = app.halogen().tenant(&forge).api(&admin).scopes(Scope::ALL);

    // Subscribers open nothing: their list is a path that the API has no route for.
    api.request(laravel::http::Method::GET, "/subscribers")
        .await
        .assert_problem_status(404);
    api.request(laravel::http::Method::PUT, "/posts")
        .json(json!({}))
        .await
        .assert_problem_status(405)
        .assert_header("allow", "GET, HEAD, POST");
    api.request(laravel::http::Method::DELETE, "/runs/01JF")
        .await
        .assert_problem_status(405);
    api.request(laravel::http::Method::GET, "/runs/01JF")
        .await
        .assert_problem_status(404);
    Ok(())
}
