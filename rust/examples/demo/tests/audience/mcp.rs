//! The readers through the newsroom's MCP server: Subscribers open nothing to AI clients, so their
//! personal data reaches no client, whoever connects it and whatever its token grants.

use app::models::{Role, Subscriber, SubscriberStatus};
use halogen::ai::Scope;
use halogen::mcp::Tool;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};

#[laravel::test]
async fn subscribers_reach_no_ai_client(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let reader = create!(Subscriber::factory() { email: "linh@example.com", status: SubscriberStatus::Subscribed })
        .recycle(&forge().await?)
        .await?;
    let mcp = app.halogen().mcp(&admin).scopes(Scope::ALL);

    let described = mcp.tool(Tool::DescribeResources, json!({})).await;
    described.assert_ok();
    let resources = described.structured()["resources"].clone();
    assert!(
        !resources
            .as_array()
            .into_iter()
            .flatten()
            .any(|resource| resource["resource"] == "subscribers"),
        "{resources}"
    );
    let calls = [
        (Tool::DescribeResources, json!({ "resource": "subscribers" })),
        (Tool::ListRecords, json!({ "resource": "subscribers" })),
        (Tool::GetRecord, json!({ "resource": "subscribers", "key": reader.id })),
        (
            Tool::UpdateRecord,
            json!({ "resource": "subscribers", "key": reader.id, "version": 1, "values": { "name": "Linh" } }),
        ),
        (
            Tool::DeleteRecord,
            json!({ "resource": "subscribers", "key": reader.id }),
        ),
    ];
    for (tool, arguments) in calls {
        mcp.tool(tool, arguments).await.assert_tool_error("not_found");
    }
    let found = mcp
        .tool(Tool::SearchRecords, json!({ "query": "linh@example.com" }))
        .await;
    found.assert_ok();
    assert!(!found.text().contains("linh@example.com"), "{}", found.text());
    Ok(())
}
