use app::models::{Comment, CommentStatus, Role, User};
use halogen::schema::{ConversationMessages, ConversationPart, MessageStatus, ToolOutput, ToolSummary, UndoneRun};
use halogen::testing::prelude::*;
use halogen::testing::{Reply, TestAssistant};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

use crate::support::{draft, forge, pending_comment, staff};

const NOTE: &str = "The user undid these calls";

const RESTORED: UndoneRun = UndoneRun {
    restored: 1,
    kept: 0,
    refused: 0,
};

/// The run in the conversation as a reload reads it.
async fn loaded_run(assistant: &TestAssistant<'_, User>) -> Option<ToolSummary> {
    let shown: ConversationMessages = serde_json::from_value(assistant.show().await.json()).expect("the conversation");
    let parts = shown.messages.into_iter().flat_map(|message| message.parts);
    parts.into_iter().find_map(|part| match part {
        ConversationPart::Tool(tool) if tool.tool_name == "run-action" => match tool.output {
            Some(ToolOutput::Summary(summary)) => Some(summary),
            _ => None,
        },
        _ => None,
    })
}

fn undo_url(run: &ToolSummary) -> String {
    let undo = run.undo.as_ref().expect("the run's undo");
    let toast = run.notification.as_ref().expect("the run's toast");
    let action = toast.actions.iter().find(|action| action.name == undo.action);
    action
        .and_then(|action| action.run_url.clone())
        .expect("the undo's URL")
}

fn approving(comment: &Comment) -> Reply {
    Reply::call(
        "run-action",
        json!({ "resource": "comments", "action": "approve-selected", "keys": [comment.id] }),
    )
}

#[laravel::test]
async fn the_model_reads_of_an_undo_with_the_next_message_and_the_user_doesn_t(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let comment = pending_comment(&draft(&staff(Role::Author).await?, "Undone").await?).await?;
    let provider = app.fake_assistant().script([
        approving(&comment),
        Reply::text("Approved."),
        Reply::text("It's pending again."),
        Reply::text("Still pending."),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&moderator);
    let asked = assistant.send("Approve it").await;
    assistant.approve(&asked).await.assert_text("Approved.");

    let undo = undo_url(&loaded_run(&assistant).await.expect("the run"));
    app.halogen::<User>()
        .undo(&undo)
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge")
        .await
        .assert_redirect();
    let run = loaded_run(&assistant).await.expect("the run");
    assert_eq!(run.undone, Some(RESTORED));
    assert!(run.undo.is_none() && run.notification.is_none(), "{run:?}");
    provider.assert_not_prompted(NOTE);

    assistant
        .send("Is it approved?")
        .await
        .assert_text("It's pending again.");
    assistant.send("And at present?").await.assert_text("Still pending.");
    for step in provider.sent().iter().rev().take(2) {
        let sent = format!("{:?}", step.messages);
        assert_eq!(sent.matches(NOTE).count(), 1, "{sent}");
    }
    assert!(!assistant.show().await.json().to_string().contains(NOTE));
    Ok(())
}

// The answer's writer rewrites its row each second until the run ends.
#[laravel::test]
async fn an_undo_taken_while_the_answer_goes_on_stays_marked(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let comment = pending_comment(&draft(&staff(Role::Author).await?, "Undone early").await?).await?;
    let provider = app
        .fake_assistant()
        .script([approving(&comment), Reply::text("Approved.").held()]);
    let assistant = app.halogen().tenant(&forge).assistant(&moderator);
    let asked = assistant.send("Approve it").await;
    asked.assert_status(MessageStatus::AwaitingApproval);

    let undone_meanwhile = async {
        let run = loop {
            if let Some(run) = loaded_run(&assistant).await {
                break run;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        };
        app.halogen::<User>()
            .undo(&undo_url(&run))
            .acting_as_past_challenge(&moderator)
            .from("/admin/forge")
            .await
            .assert_redirect();
        provider.release();
    };
    let (answered, ()) = tokio::join!(assistant.approve(&asked), undone_meanwhile);
    answered.assert_text("Approved.");

    let run = loaded_run(&assistant).await.expect("the run");
    assert_eq!(run.undone, Some(RESTORED));
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Pending);
    Ok(())
}

#[laravel::test]
async fn an_undo_outlives_its_conversation_and_not_its_time(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Undone late").await?;
    let (first, second) = (pending_comment(&post).await?, pending_comment(&post).await?);
    let _provider = app.fake_assistant().script([
        approving(&first),
        Reply::text("Approved."),
        approving(&second),
        Reply::text("Approved."),
    ]);

    let deleted = app.halogen().tenant(&forge).assistant(&moderator);
    deleted.approve(&deleted.send("Approve it").await).await;
    let undo = undo_url(&loaded_run(&deleted).await.expect("the run"));
    let id = deleted.conversation().expect("the conversation");
    deleted
        .request_to(laravel::http::Method::DELETE, &format!("/{id}"))
        .await
        .assert_status(204);
    app.halogen::<User>()
        .undo(&undo)
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge")
        .await
        .assert_redirect();
    assert_eq!(Comment::find_or_fail(first.id).await?.status, CommentStatus::Pending);

    let late = app.halogen().tenant(&forge).assistant(&moderator);
    late.approve(&late.send("Approve the other").await).await;
    undo_url(&loaded_run(&late).await.expect("the run"));
    app.travel(11.minutes());
    let run = loaded_run(&late).await.expect("the run");
    assert!(
        run.undo.is_none() && run.undone.is_none() && run.notification.is_none(),
        "{run:?}"
    );
    Ok(())
}
