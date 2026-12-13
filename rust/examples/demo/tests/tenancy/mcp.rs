//! The titles through the newsroom's MCP server: under The Forge's URL, `/admin/forge/mcp`, an agent
//! reaches The Forge's records alone, and a staff member's agent reaches no title that she doesn't
//! work for.

use app::models::{Post, Role};
use halogen::mcp::Tool;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{anvil, draft, forge, staff};

#[laravel::test]
async fn an_editor_of_the_forge_finds_no_post_of_the_anvil(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let ours = draft(&writer, "Async traits, a year on").await?;
    let theirs = create!(Post::factory() { user: &writer, title: "Forging in the cold" })
        .recycle(&anvil)
        .await?;
    let mcp = app.halogen().tenant(&forge).mcp(&editor);

    mcp.tool(Tool::GetRecord, json!({ "resource": "posts", "key": theirs.id }))
        .await
        .assert_tool_error("not_found");
    mcp.tool(Tool::GetRecord, json!({ "resource": "posts", "key": ours.id }))
        .await
        .assert_ok()
        .assert_structured(json!({ "title": "Async traits, a year on" }));
    let listed = mcp.tool(Tool::ListRecords, json!({ "resource": "posts" })).await;
    listed.assert_ok();
    let text = listed.text();
    assert!(text.contains("Async traits, a year on"), "{text}");
    assert!(!text.contains("Forging in the cold"), "{text}");

    // The Anvil's URL refuses her agent, as the panel refuses her its pages.
    app.halogen()
        .tenant(&anvil)
        .mcp(&editor)
        .call("tools/list", json!({}))
        .await
        .assert_status(404);
    Ok(())
}
