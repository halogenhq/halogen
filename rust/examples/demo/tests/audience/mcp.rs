//! The audience through the newsroom's MCP server, under The Forge: Subscribers open nothing to AI
//! clients, so their personal data reaches no client, whoever connects it and whatever its token
//! grants, and an editor's agent sends the week's issue on the queue and follows the send as a task.

use app::admin::actions::SendIssue;
use app::admin::resources::IssueResource;
use app::models::{DatabaseNotification, HeadingBlock, Issue, IssueSection, Role, Subscriber, SubscriberStatus};
use halogen::ai::{Scope, Tool};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{notification, queue};
use serde_json::{Value, json};

use crate::support::{forge, staff};

/// A client that answers forms and polls tasks.
fn polls_tasks() -> Value {
    json!({ "elicitation": { "form": {} }, "extensions": { "io.modelcontextprotocol/tasks": {} } })
}

/// The Forge's issue `number`, with a section to send.
async fn issue(number: i32) -> laravel::Result<Issue> {
    let sections = vec![IssueSection::Heading(HeadingBlock {
        content: "This week".into(),
    })];
    create!(Issue::factory() { number: number, subject: "Rust 1.92 lands", sections: Json(sections) })
        .recycle(&forge().await?)
        .await
}

#[laravel::test]
async fn subscribers_reach_no_ai_client(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let reader = create!(Subscriber::factory() { email: "linh@example.com", status: SubscriberStatus::Subscribed })
        .recycle(&forge)
        .await?;
    let mcp = app.halogen().tenant(&forge).mcp(&admin).scopes(Scope::ALL);

    let described = mcp.tool(Tool::DescribeResources, json!({})).await;
    described.assert_ok();
    let resources = described.structured()["resources"].clone();
    let slugs: Vec<&str> = resources
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|resource| resource["resource"].as_str())
        .collect();
    assert!(
        slugs.contains(&"issues"),
        "the title's other records are open: {slugs:?}"
    );
    assert!(!slugs.contains(&"subscribers"), "{slugs:?}");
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
        (
            Tool::RunAction,
            json!({ "resource": "subscribers", "action": "unsubscribe-selected", "keys": [reader.id] }),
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

#[laravel::test]
async fn an_editor_s_agent_follows_the_issue_s_send_as_a_task(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let colleague = staff(Role::Editor).await?;
    let ready = issue(2).await?;
    let queued = queue::fake();
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions])
        .capabilities(polls_tasks());

    let asked = mcp
        .tool(
            Tool::RunAction,
            json!({ "resource": "issues", "action": "send-issue", "keys": [ready.id] }),
        )
        .await;
    asked.assert_input_required();
    let task = mcp.accept(&asked).await.assert_task_started::<SendIssue>(&queued);

    let polled = mcp.task(&task).await;
    let result = polled.assert_ok().result();
    assert_eq!(result["status"], "working", "{result}");
    assert_eq!(result["pollIntervalMs"], 5000, "{result}");

    // Another editor's client finds no such task, and can't cancel it.
    let theirs = app
        .halogen()
        .tenant(&forge)
        .mcp(&colleague)
        .scopes([Scope::Read, Scope::Actions])
        .capabilities(polls_tasks());
    theirs.task(&task).await.assert_error_code(-32602);
    theirs.cancel_task(&task).await.assert_error_code(-32602);
    mcp.task("forged").await.assert_error_code(-32602);

    mcp.cancel_task(&task).await.assert_ok();
    let result = mcp.task(&task).await.assert_ok().result();
    assert_eq!(result["status"], "cancelled", "{result}");
    Ok(())
}

#[laravel::test]
async fn a_finished_task_reports_each_record_s_outcome(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    create!(Subscriber::factory() { email: "ada@example.com", status: SubscriberStatus::Subscribed })
        .recycle(&forge)
        .await?;
    let ready = issue(4).await?;
    let queued = queue::fake();
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions])
        .capabilities(polls_tasks());
    let asked = mcp
        .tool(
            Tool::RunAction,
            json!({ "resource": "issues", "action": "send-issue", "keys": [ready.id] }),
        )
        .await;
    asked.assert_input_required();
    let task = mcp.accept(&asked).await.assert_task_started::<SendIssue>(&queued);

    let (jobs, finished) = queued.queued_run::<IssueResource, DatabaseNotification, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    let _notifications = notification::fake();
    app.callback(finished).finally().await?;
    app.job(queued.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();

    let result = mcp.task(&task).await.assert_ok().result();
    assert_eq!(result["status"], "completed", "{result}");
    assert_eq!(
        result["result"]["structuredContent"]["records"],
        json!([{ "key": ready.id.to_string(), "outcome": "succeeded" }]),
        "{result}"
    );
    Ok(())
}

#[laravel::test]
async fn without_tasks_the_send_answers_its_batch_at_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let ready = issue(3).await?;
    let queued = queue::fake();
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions]);

    let asked = mcp
        .tool(
            Tool::RunAction,
            json!({ "resource": "issues", "action": "send-issue", "keys": [ready.id] }),
        )
        .await;
    asked.assert_input_required();
    let sent = mcp.accept(&asked).await;
    sent.assert_ok().assert_structured(json!({
        "resource": "issues",
        "action": "send-issue",
        "queued": true,
        "label": "Send",
        "records": 1,
    }));
    assert!(sent.structured()["run"].is_string());
    queued.assert_action_queued::<SendIssue>();
    Ok(())
}
