//! A meetup's programme through the newsroom's MCP server: an agent reads the agenda of one meetup at
//! a time, under the meetup's key, and never every meetup's at once.

use app::models::{AgendaItem, Role};
use halogen::ai::Tool;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::meetup;
use crate::support::{forge, staff};

fn titles(records: &Value) -> Vec<String> {
    records
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|record| record["title"].as_str().map(str::to_owned))
        .collect()
}

#[laravel::test]
async fn an_agent_reads_a_meetup_s_agenda_under_the_meetup(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let hanoi = meetup("Rust Hanoi #12").await?;
    let saigon = meetup("Rust Saigon #3").await?;
    let keynote = create!(AgendaItem::factory() { meetup: &hanoi, title: "Async traits in practice" }).await?;
    create!(AgendaItem::factory() { meetup: &saigon, title: "Embedded Rust on a budget" }).await?;
    let mcp = app.halogen().tenant(&forge().await?).mcp(&editor);

    let described = mcp
        .tool(Tool::DescribeResources, json!({ "resource": "agenda-items" }))
        .await;
    described.assert_ok().assert_structured(json!({
        "resources": [{ "resource": "agenda-items", "parent": { "resource": "meetups", "required": true } }],
    }));

    // Without its meetup, a list would be every meetup's agenda: the call names the meetup instead.
    mcp.tool(Tool::ListRecords, json!({ "resource": "agenda-items" }))
        .await
        .assert_tool_error("invalid");

    let listed = mcp
        .tool(
            Tool::ListRecords,
            json!({ "resource": "agenda-items", "parent": hanoi.id }),
        )
        .await;
    listed.assert_ok();
    assert_eq!(titles(&listed.structured()["records"]), ["Async traits in practice"]);
    let listed = mcp
        .tool(
            Tool::ListRecords,
            json!({ "resource": "agenda-items", "parent": saigon.id }),
        )
        .await;
    listed.assert_ok();
    assert_eq!(titles(&listed.structured()["records"]), ["Embedded Rust on a budget"]);

    // A slot under another meetup's key isn't found, nor is a meetup that doesn't exist.
    mcp.tool(
        Tool::GetRecord,
        json!({ "resource": "agenda-items", "parent": saigon.id, "key": keynote.id }),
    )
    .await
    .assert_tool_error("not_found");
    mcp.tool(
        Tool::GetRecord,
        json!({ "resource": "agenda-items", "parent": hanoi.id, "key": keynote.id }),
    )
    .await
    .assert_ok()
    .assert_structured(json!({ "title": "Async traits in practice" }));
    mcp.tool(
        Tool::ListRecords,
        json!({ "resource": "agenda-items", "parent": 999_999 }),
    )
    .await
    .assert_tool_error("not_found");
    // A meetup takes no parent.
    mcp.tool(Tool::ListRecords, json!({ "resource": "meetups", "parent": hanoi.id }))
        .await
        .assert_tool_error("invalid");
    Ok(())
}
