//! The review desk through the newsroom's MCP server, under The Forge: an editor's agent publishes a
//! post that she read once she confirms it, a post that its writer changed since runs nothing,
//! whether or not she confirmed it already, and a publish without the version she read asks her
//! nothing.

use app::models::{Post, Role, User};
use halogen::ai::Scope;
use halogen::mcp::Tool;
use halogen::testing::TestMcp;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{draft, forge, staff};

/// The version of `post` that get-record gives `mcp`'s client.
async fn version<T>(mcp: &TestMcp<'_, User, T>, post: &Post) -> Value {
    let read = mcp
        .tool(Tool::GetRecord, json!({ "resource": "posts", "key": post.id }))
        .await;
    read.assert_ok();
    read.structured()["version"].clone()
}

#[laravel::test]
async fn an_editor_s_agent_publishes_a_post_once_she_confirms_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Async traits, a year on").await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions]);

    mcp.tools().await.assert_listed([Tool::RunAction]);
    let version = version(&mcp, &post).await;
    let asked = mcp
        .tool(
            Tool::RunAction,
            json!({ "resource": "posts", "action": "publish", "keys": [post.id], "version": version }),
        )
        .await;
    assert_eq!(asked.assert_input_required(), "Publish “Async traits, a year on”?");
    assert!(
        !Post::find_or_fail(post.id).await?.published,
        "nothing runs before she answers"
    );

    mcp.accept(&asked).await.assert_ok().assert_structured(json!({
        "resource": "posts",
        "action": "publish",
        "outcomes": [{ "key": post.id.to_string(), "title": "Async traits, a year on", "outcome": "succeeded" }],
    }));
    assert!(Post::find_or_fail(post.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn a_post_changed_since_its_version_was_read_publishes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Pinning in practice").await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions]);
    let read = version(&mcp, &post).await;
    let arguments = json!({ "resource": "posts", "action": "publish", "keys": [post.id], "version": read.clone() });

    // The editor confirmed the publish of the post as she read it, then its writer saved it again.
    let asked = mcp.tool(Tool::RunAction, arguments.clone()).await;
    asked.assert_input_required();
    app.halogen()
        .tenant(&forge)
        .mcp(&writer)
        .scopes([Scope::Read, Scope::Write])
        .tool(
            Tool::UpdateRecord,
            json!({ "resource": "posts", "key": post.id, "version": read, "values": { "title": "Pinning, in practice" } }),
        )
        .await
        .assert_ok();
    mcp.accept(&asked).await.assert_tool_error("stale");
    assert!(!Post::find_or_fail(post.id).await?.published);

    // Asked again with the stale version, the agent learns at once, before the editor is asked.
    mcp.tool(Tool::RunAction, arguments).await.assert_tool_error("stale");
    Ok(())
}

#[laravel::test]
async fn a_publish_without_the_post_s_version_asks_the_editor_nothing_and_publishes_nothing(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Error handling, revisited").await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions]);

    for arguments in [
        json!({ "resource": "posts", "action": "publish", "keys": [post.id] }),
        json!({ "resource": "posts", "action": "publish", "keys": [post.id], "version": null }),
    ] {
        let refused = mcp.tool(Tool::RunAction, arguments).await;
        refused.assert_tool_error("invalid");
        assert!(refused.text().contains("`version`"), "{}", refused.text());
    }
    assert!(!Post::find_or_fail(post.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn a_client_that_opens_urls_alone_confirms_the_publish_in_the_panel(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Arenas without tears").await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions])
        .capabilities(json!({ "elicitation": { "url": {} } }));
    let version = version(&mcp, &post).await;

    let asked = mcp
        .tool(
            Tool::RunAction,
            json!({ "resource": "posts", "action": "publish", "keys": [post.id], "version": version }),
        )
        .await;
    asked.assert_input_required_at(&format!(
        "http://localhost/admin/forge/posts?action=publish&record={}",
        post.id
    ));
    mcp.accept(&asked).await.assert_tool_error("confirm_in_panel");
    assert!(
        !Post::find_or_fail(post.id).await?.published,
        "the panel's modal publishes it"
    );
    Ok(())
}

#[laravel::test]
async fn an_admin_s_agent_reads_the_desk_by_stage_and_sums_no_fee(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let writer = staff(Role::Author).await?;
    draft(&writer, "Async traits, a year on").await?;
    draft(&writer, "Pinning in practice").await?;
    let mcp = app.halogen().tenant(&forge).mcp(&admin);

    let listed = mcp
        .tool(
            Tool::ListRecords,
            json!({ "resource": "posts", "group": "stage", "summaries": true }),
        )
        .await;
    listed.assert_ok();
    let page = listed.structured();
    assert!(
        page["groups"].as_array().is_some_and(|groups| !groups.is_empty()),
        "{page}"
    );
    // The fee is the list's one sum, and no AI client reads it, an admin's included.
    let summaries = serde_json::to_string(&page["summaries"])?;
    assert!(!summaries.contains("fee"), "{summaries}");
    mcp.tool(Tool::ListRecords, json!({ "resource": "posts", "group": "fee" }))
        .await
        .assert_tool_error("invalid");
    Ok(())
}
