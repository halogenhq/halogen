//! The comment queue through the newsroom's MCP server, under The Forge: a moderator's agent deletes
//! spam once she confirms it, and approves every pending comment but a few in one call, with each
//! comment's outcome, and never reads a reader's email.

use app::admin::resources::CommentResource;
use app::models::{Comment, CommentStatus, Post, Role};
use halogen::ai::{Scope, Tool};
use halogen::events::Origin;
use halogen::testing::McpResponse;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::support::{forge, pending_comment, staff};

#[laravel::test]
async fn a_moderator_s_agent_deletes_a_comment_once_she_confirms_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = Post::factory().recycle(&forge).create().await?;
    let spam = pending_comment(&post).await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&moderator)
        .scopes([Scope::Read, Scope::Delete]);

    let asked = mcp
        .tool(Tool::DeleteRecord, json!({ "resource": "comments", "key": spam.id }))
        .await;
    // The client is kept from the reader's email, which the resource's computed title may read, so
    // the confirmation names the comment by its reader.
    let message = asked.assert_input_required();
    assert_eq!(message, format!("Delete “{}”?", spam.author_name));
    assert!(
        Comment::find(spam.id).await?.is_some(),
        "nothing is deleted before she answers"
    );

    mcp.accept(&asked)
        .await
        .assert_ok()
        .assert_structured(json!({ "resource": "comments", "deleted": true }));
    assert!(
        Comment::find_or_fail(spam.id).await?.deleted_at.is_some(),
        "the comment waits in the trash"
    );
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<CommentResource>(
            spam.id,
            |entry| matches!(&entry.origin, Origin::Mcp { client, .. } if client == "MCP client"),
        )
        .await;
    Ok(())
}

#[laravel::test]
async fn a_declined_or_cancelled_delete_deletes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = Post::factory().recycle(&forge).create().await?;
    let comment = pending_comment(&post).await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&moderator)
        .scopes([Scope::Read, Scope::Delete]);
    let arguments = json!({ "resource": "comments", "key": comment.id });

    let asked = mcp.tool(Tool::DeleteRecord, arguments.clone()).await;
    asked.assert_input_required();
    mcp.decline(&asked).await.assert_tool_error("cancelled");
    let asked = mcp.tool(Tool::DeleteRecord, arguments).await;
    asked.assert_input_required();
    mcp.cancel(&asked).await.assert_tool_error("cancelled");
    assert!(Comment::find(comment.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn a_forged_expired_reused_or_borrowed_confirmation_deletes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = Post::factory().recycle(&forge).create().await?;
    let (first, second) = (pending_comment(&post).await?, pending_comment(&post).await?);
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&moderator)
        .scopes([Scope::Read, Scope::Delete]);
    let accept = json!({ "confirm": { "action": "accept", "content": { "confirm": true } } });
    let retry = |key: Value, state: &str| {
        json!({
            "name": "delete-record",
            "arguments": { "resource": "comments", "key": key },
            "inputResponses": accept,
            "requestState": state,
        })
    };
    let error = |response: &McpResponse| {
        let result = response.assert_ok().result();
        assert_eq!(result["isError"], true, "{result}");
        result["structuredContent"]["error"].clone()
    };

    let forged = mcp.call("tools/call", retry(json!(first.id), "forged")).await;
    assert_eq!(error(&forged), "invalid_confirmation");

    // A confirmation of one comment's delete deletes no other.
    let asked = mcp
        .tool(Tool::DeleteRecord, json!({ "resource": "comments", "key": first.id }))
        .await;
    asked.assert_input_required();
    let borrowed = mcp
        .call("tools/call", retry(json!(second.id), &asked.request_state()))
        .await;
    assert_eq!(error(&borrowed), "invalid_confirmation");
    assert!(Comment::find(second.id).await?.is_some());

    // A confirmation runs its call once.
    mcp.accept(&asked).await.assert_ok();
    let first_again = pending_comment(&post).await?;
    let reused = mcp.accept(&asked).await;
    reused.assert_tool_error("invalid_confirmation");
    assert!(Comment::find(first_again.id).await?.is_some());

    // Five minutes later, the user's answer comes too late.
    let asked = mcp
        .tool(Tool::DeleteRecord, json!({ "resource": "comments", "key": second.id }))
        .await;
    asked.assert_input_required();
    app.travel(6.minutes());
    mcp.accept(&asked).await.assert_tool_error("invalid_confirmation");
    assert!(Comment::find(second.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn a_reader_s_email_reaches_no_ai_client(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = Post::factory().recycle(&forge).create().await?;
    let comment = create!(Comment::factory() {
        post: &post,
        status: CommentStatus::Pending,
        author_name: "Quill Reader",
        author_email: "quill.reader@readers.test",
    })
    .await?;
    let mcp = app.halogen().tenant(&forge).mcp(&moderator);

    let described = mcp
        .tool(Tool::DescribeResources, json!({ "resource": "comments" }))
        .await;
    let listed = mcp
        .tool(
            Tool::ListRecords,
            json!({ "resource": "comments", "search": "Quill Reader" }),
        )
        .await;
    let read = mcp
        .tool(Tool::GetRecord, json!({ "resource": "comments", "key": comment.id }))
        .await;
    for answer in [&described, &listed, &read] {
        answer.assert_ok();
        let text = answer.structured().to_string();
        assert!(
            !text.contains("quill.reader@readers.test") && !text.contains("author_email"),
            "{text}"
        );
    }
    // The list describes each reader with their email, which leaves with the field.
    listed.assert_structured(json!({ "records": [{ "key": comment.id.to_string() }] }));
    // The comment's title, which the resource computes, may read any field, so the client reads the
    // reader's name in its place.
    read.assert_structured(json!({ "title": "Quill Reader" }));
    Ok(())
}

#[laravel::test]
async fn a_client_without_form_elicitation_deletes_nothing_itself(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = Post::factory().recycle(&forge).create().await?;
    let comment = pending_comment(&post).await?;
    let arguments = json!({ "resource": "comments", "key": comment.id });
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&moderator)
        .scopes([Scope::Read, Scope::Delete]);

    let without = mcp.capabilities(json!({}));
    without
        .tool(Tool::DeleteRecord, arguments.clone())
        .await
        .assert_tool_error("confirmation_unavailable");
    // The queue's own delete asks nothing, since its toast takes the comment back from the trash, but
    // the link of a client that opens URLs alone has the panel ask.
    let in_panel = without.capabilities(json!({ "elicitation": { "url": {} } }));
    let asked = in_panel.tool(Tool::DeleteRecord, arguments).await;
    asked.assert_input_required_at(&format!(
        "http://localhost/admin/forge/comments?action=delete&record={}",
        comment.id
    ));
    in_panel.accept(&asked).await.assert_tool_error("confirm_in_panel");
    assert!(Comment::find(comment.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn a_moderator_approves_every_pending_comment_but_two_in_one_call(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = Post::factory().recycle(&forge).create().await?;
    let mut pending = Vec::new();
    for _ in 0..5 {
        pending.push(pending_comment(&post).await?);
    }
    let spam = create!(Comment::factory() { post: &post, status: CommentStatus::Spam }).await?;
    let held = [pending[0].id, pending[1].id];
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&moderator)
        .scopes([Scope::Read, Scope::Actions]);

    let ran = mcp
        .tool(
            Tool::RunAction,
            json!({
                "resource": "comments",
                "action": "approve-selected",
                "selection": { "all": true, "read": "pending", "except": held },
            }),
        )
        .await;
    ran.assert_ok()
        .assert_structured(json!({ "action": "approve-selected" }));
    let outcomes = ran.structured()["outcomes"].clone();
    let keys: Vec<Value> = outcomes
        .as_array()
        .into_iter()
        .flatten()
        .map(|outcome| outcome["key"].clone())
        .collect();
    assert_eq!(keys.len(), 3, "{outcomes}");
    for comment in &pending[2..] {
        assert!(keys.contains(&json!(comment.id.to_string())), "{outcomes}");
        assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Approved);
    }
    assert!(
        outcomes
            .as_array()
            .into_iter()
            .flatten()
            .all(|outcome| outcome["outcome"] == "succeeded"),
        "{outcomes}"
    );
    // A comment's title, which the resource computes, may read the reader's email.
    assert!(
        outcomes
            .as_array()
            .into_iter()
            .flatten()
            .all(|outcome| outcome.get("title").is_none()),
        "{outcomes}"
    );
    for key in held {
        assert_eq!(Comment::find_or_fail(key).await?.status, CommentStatus::Pending);
    }
    assert_eq!(Comment::find_or_fail(spam.id).await?.status, CommentStatus::Spam);

    // A selection names a tab of the list, never a column that the list doesn't filter by.
    mcp.tool(
        Tool::RunAction,
        json!({
            "resource": "comments",
            "action": "approve-selected",
            "selection": { "all": true, "filters": { "status": "pending" } },
        }),
    )
    .await
    .assert_tool_error("invalid");
    Ok(())
}

#[laravel::test]
async fn a_confirmation_covers_the_comments_that_it_named(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = Post::factory().recycle(&forge).create().await?;
    let first = pending_comment(&post).await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&moderator)
        .scopes([Scope::Read, Scope::Actions, Scope::Delete]);
    let asked = mcp
        .tool(
            Tool::RunAction,
            json!({ "resource": "comments", "action": "delete", "selection": { "all": true, "read": "pending" } }),
        )
        .await;
    asked.assert_input_required();

    let later = pending_comment(&post).await?;
    mcp.accept(&asked).await.assert_ok();
    assert!(Comment::find_or_fail(first.id).await?.deleted_at.is_some());
    assert!(Comment::find_or_fail(later.id).await?.deleted_at.is_none());

    // A comment that changed since the question stays, though the call named no version.
    let asked = mcp
        .tool(Tool::DeleteRecord, json!({ "resource": "comments", "key": later.id }))
        .await;
    asked.assert_input_required();
    let mut changed = Comment::find_or_fail(later.id).await?;
    let next = changed.lock_version + 1;
    changed
        .update()
        .status(CommentStatus::Approved)
        .lock_version(next)
        .await?;
    mcp.accept(&asked).await.assert_tool_error("stale");
    assert!(Comment::find_or_fail(later.id).await?.deleted_at.is_none());
    Ok(())
}
