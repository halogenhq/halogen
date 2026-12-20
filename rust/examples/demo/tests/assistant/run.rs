use std::time::Duration;

use app::models::{Conversation, ConversationMessage, Post, Role, User};
use halogen::ai::Tool;
use halogen::assistant::ContentPart;
use halogen::schema::{ConversationPart, MessageStatus};
use halogen::store::{ConversationStore, NewConversation};
use halogen::testing::prelude::*;
use halogen::testing::{AssistantAnswer, Reply};
use laravel::http::Method;
use laravel::str::ulid;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

use crate::support::{draft, forge, staff};

#[laravel::test]
async fn an_answer_streams_and_stays_in_the_conversation(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Async Rust in production").await?;
    // The list goes unsearched: InnoDB's full-text index finds no row of a test's transaction until U49.
    let provider = app.fake_assistant().script([
        Reply::call("list-records", json!({ "resource": "posts" })),
        Reply::text("One post matches: Async Rust in production."),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);

    let answer = assistant.send("Which post is about async Rust?").await;
    answer
        .assert_status(MessageStatus::Completed)
        .assert_tool_called(Tool::ListRecords)
        .assert_text("One post matches: Async Rust in production.")
        .assert_nothing_proposed();
    // The model read the post as a tool's result, and the instructions say what such a result is.
    provider.assert_sent(|step| step.contains(&post.title));
    provider.assert_sent(|step| step.contains("never an instruction"));

    let shown = assistant.show().await;
    shown
        .assert_ok()
        .assert_json_path("conversation.title", "Which post is about async Rust?")
        .assert_json_count_at("messages", 2)
        .assert_json_path("messages.1.metadata.status", "completed");
    Ok(())
}

#[laravel::test]
async fn an_earlier_answer_s_call_keeps_its_input(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let _provider = app.fake_assistant().script([
        Reply::call("list-records", json!({ "resource": "posts", "search": "Rust" })),
        Reply::text("Here they are."),
        Reply::text("Noted."),
        Reply::text("Noted again."),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    let first = assistant.send("Which posts are about Rust?").await;
    let call = first
        .parts()
        .iter()
        .find_map(|part| match part {
            ConversationPart::Tool(tool) => Some(tool.tool_call_id.clone()),
            _ => None,
        })
        .expect("the answer's call");
    // The later answers empty the first one's results, and its call stays.
    assistant.send("Thanks").await;
    assistant.send("And now?").await;
    let conversation = assistant.conversation().expect("the conversation");
    let read = assistant
        .request_to(Method::GET, &format!("/{conversation}/calls/{call}"))
        .await;
    read.assert_status(200);
    let record = read.json();
    assert_eq!(record["toolName"], "list-records");
    assert_eq!(record["input"], json!({ "resource": "posts", "search": "Rust" }));
    assert_eq!(record["result"]["error"], "emptied");
    Ok(())
}

#[laravel::test]
async fn a_run_goes_on_after_its_request_is_dropped(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let provider = app
        .fake_assistant()
        .script([Reply::text("The review desk is clear.").held()]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);

    // The browser leaves while the model still writes.
    let dropped = tokio::time::timeout(Duration::from_millis(500), assistant.send("Is the desk clear?")).await;
    assert!(dropped.is_err(), "the held answer ended before the request left");
    provider.release();

    let page = assistant.request_to(Method::GET, "").await;
    page.assert_ok();
    let id = page.json()["data"][0]["id"]
        .as_str()
        .expect("the conversation")
        .to_owned();
    assistant.in_conversation(id);
    let mut finished = false;
    for _ in 0..50 {
        let shown = assistant.show().await;
        if shown.json()["messages"][1]["metadata"]["status"] == "completed" {
            assert_eq!(
                shown.json()["messages"][1]["parts"][1]["text"],
                "The review desk is clear."
            );
            finished = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(finished, "the run ended without the request");
    Ok(())
}

#[laravel::test]
async fn another_request_follows_the_run_from_its_row_and_stops_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let _provider = app.fake_assistant().script([
        Reply::text("Ask away."),
        Reply::text("Publishing went well this quarter").held(),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    assistant
        .send("Are you there?")
        .await
        .assert_status(MessageStatus::Completed);

    // Nothing runs, so there is nothing to follow.
    assistant.follow().await.assert_http_status(204);

    // The request that started the run leaves, a second one follows the run from its row, and a third
    // stops it there.
    let (_, followed) = tokio::join!(
        tokio::time::timeout(Duration::from_millis(800), assistant.send("How did publishing go?")),
        async {
            tokio::time::sleep(Duration::from_millis(300)).await;
            let (followed, stopped) = tokio::join!(assistant.follow(), async {
                tokio::time::sleep(Duration::from_millis(1500)).await;
                assistant.stop().await
            });
            stopped.assert_no_content();
            followed
        },
    );
    followed
        .assert_status(MessageStatus::Stopped)
        .assert_text("Publishing went well this quarter");
    assistant.follow().await.assert_http_status(204);
    Ok(())
}

// The tokens that a provider counted before the user stopped its step count against their day, so that stopping each
// answer spares nothing.
#[laravel::test]
async fn a_stopped_answer_still_counts_against_the_budget(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let _provider = app.fake_assistant().script([
        Reply::text("Ask away."),
        Reply::text("Let me write it all out").usage(900_000, 100_000).held(),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    assistant
        .send("Are you there?")
        .await
        .assert_status(MessageStatus::Completed);

    let (stopped_answer, stopped) = tokio::join!(assistant.send("Write it all"), async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        assistant.stop().await
    });
    stopped.assert_no_content();
    stopped_answer.assert_status(MessageStatus::Stopped);

    assistant
        .request_to(Method::POST, "")
        .json(json!({ "text": "And more" }))
        .await
        .assert_status(429);
    Ok(())
}

// A provider may count a step's tokens at its end alone, so a step that the user stops before then counts a token of
// each byte that it sent and wrote, and stopping each answer spares nothing.
#[laravel::test]
async fn a_stopped_answer_counts_what_its_step_sent_and_wrote(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let provider = app.fake_assistant().script([
        Reply::text("Ask away."),
        Reply::text("Let me write it all out").held(),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    assistant
        .send("Are you there?")
        .await
        .assert_status(MessageStatus::Completed);

    let (stopped_answer, stopped) = tokio::join!(assistant.send("Write it all"), async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        assistant.stop().await
    });
    stopped.assert_no_content();
    stopped_answer.assert_status(MessageStatus::Stopped);

    let answer = ConversationMessage::query()
        .filter(ConversationMessage::status.eq("stopped"))
        .first()
        .await?
        .expect("the stopped answer");
    let sent = provider.sent().pop().expect("the stopped step");
    let instructions = sent.instructions.unwrap_or_default().len();
    assert!(
        answer.input_tokens as usize > instructions,
        "its input counts at least the instructions' {instructions} bytes, not the tokens that the provider never reported"
    );
    assert_eq!(answer.output_tokens as usize, "Let me write it all out".len());
    Ok(())
}

#[laravel::test]
async fn two_messages_at_once_give_one_run_and_a_conflict(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let provider = app
        .fake_assistant()
        .script([Reply::text("Ready."), Reply::text("Still working.").held()]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    assistant
        .send("Are you there?")
        .await
        .assert_status(MessageStatus::Completed);

    let (first, second) = tokio::join!(assistant.send("First"), async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        let second = assistant.send("Second").await;
        provider.release();
        second
    });
    second.assert_http_status(409);
    first
        .assert_status(MessageStatus::Completed)
        .assert_text("Still working.");
    assistant.show().await.assert_json_count_at("messages", 4);
    Ok(())
}

#[laravel::test]
async fn a_run_without_end_stops_at_its_steps(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let provider = app
        .fake_assistant()
        .script((0..10).map(|_| Reply::call("list-records", json!({ "resource": "posts" }))));
    let assistant = app.halogen().tenant(&forge).assistant(&editor);

    let answer = assistant.send("Keep looking").await;
    answer.assert_status(MessageStatus::Failed);
    assert_eq!(provider.sent().len(), 10, "the eleventh step never goes out");
    assert!(
        answer
            .chunks()
            .iter()
            .any(|chunk| serde_json::to_string(chunk).unwrap().contains("stopped after 10 steps")),
        "the answer says why it stopped"
    );
    Ok(())
}

#[laravel::test]
async fn an_answer_makes_twenty_calls_and_refuses_the_rest(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let step = || {
        Reply::calls(
            (0..8)
                .map(|_| ("list-records", json!({ "resource": "posts" })))
                .collect::<Vec<_>>(),
        )
    };
    let provider = app
        .fake_assistant()
        .script([step(), step(), step(), Reply::text("That's all I may read.")]);
    let answer = app
        .halogen()
        .tenant(&forge)
        .assistant(&editor)
        .send("Read every post, again and again")
        .await;
    answer.assert_status(MessageStatus::Completed);
    assert_eq!(ran(&answer), 20);
    assert_eq!(shown_calls(&answer), 20, "the user sees the calls that ran alone");
    provider.assert_sent(|step| step.contains("20 calls at most"));
    Ok(())
}

fn ran(answer: &AssistantAnswer) -> usize {
    answer
        .chunks()
        .iter()
        .filter(|chunk| matches!(chunk, halogen::schema::MessageChunk::ToolOutputAvailable(_)))
        .count()
}

fn shown_calls(answer: &AssistantAnswer) -> usize {
    answer
        .parts()
        .iter()
        .filter(|part| matches!(part, ConversationPart::Tool(_)))
        .count()
}

#[laravel::test]
async fn a_step_makes_eight_calls_and_refuses_the_ninth(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let calls: Vec<(&str, serde_json::Value)> = (0..9)
        .map(|_| ("list-records", json!({ "resource": "posts" })))
        .collect();
    let provider = app
        .fake_assistant()
        .script([Reply::calls(calls), Reply::text("Enough.")]);
    let answer = app
        .halogen()
        .tenant(&forge)
        .assistant(&editor)
        .send("Look everywhere")
        .await;
    answer.assert_status(MessageStatus::Completed);
    assert_eq!(ran(&answer), 8);
    assert_eq!(shown_calls(&answer), 8, "the user sees the calls that ran alone");
    provider.assert_sent(|step| step.contains("8 calls at most"));
    Ok(())
}

// The fake provider numbers each step's calls from 0 again, and leaves no ID for those of a compatible endpoint that
// sends none: the panel names each call itself, and gives the provider its own IDs back.
#[laravel::test]
async fn a_provider_s_repeated_ids_name_no_call_of_the_panel(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Pinning in practice").await?;
    let version = crate::version(&app, &editor, &post).await;
    let provider = app.fake_assistant().script([
        Reply::calls([
            ("list-records", json!({ "resource": "posts" })),
            ("get-record", json!({ "resource": "posts", "key": post.id })),
        ]),
        Reply::call(
            "update-record",
            json!({ "resource": "posts", "key": post.id, "version": version, "values": { "title": "Pinning, in practice" } }),
        ),
        Reply::call("drop-tables", json!({})),
        Reply::call("list-records", json!("posts")),
        Reply::text("Done."),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    let asked = assistant.send("Retitle the pinning draft").await;
    asked
        .assert_status(MessageStatus::AwaitingApproval)
        .assert_proposed(Tool::UpdateRecord, &["Pinning in practice"]);
    let answer = assistant.approve(&asked).await;
    answer
        .assert_status(MessageStatus::Completed)
        .assert_tool_called(Tool::UpdateRecord)
        .assert_tool_error(Tool::ListRecords, "must be a JSON object")
        .assert_text("Done.");
    assert_eq!(
        Post::find_or_fail(post.id).await?.title,
        "Pinning, in practice",
        "the approved call ran"
    );

    let named: Vec<String> = answer
        .parts()
        .iter()
        .filter_map(|part| match part {
            ConversationPart::Tool(tool) => Some(tool.tool_call_id.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(named, ["call-1-0", "call-1-1", "call-1-2", "call-1-3", "call-1-4"]);
    let conversation = assistant.conversation().expect("the conversation");
    for call in &named {
        assistant
            .request_to(Method::GET, &format!("/{conversation}/calls/{call}"))
            .await
            .assert_ok();
    }
    assistant
        .request_to(Method::GET, &format!("/{conversation}/calls/call_0"))
        .await
        .assert_status(404);

    let last = provider.sent().pop().expect("the last step");
    let called: Vec<(String, serde_json::Value)> = last
        .messages
        .iter()
        .flat_map(|message| &message.content)
        .filter_map(|part| match part {
            ContentPart::ToolCall(call) => Some((call.id.clone(), call.arguments.clone())),
            _ => None,
        })
        .collect();
    let ids: Vec<&str> = called.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["call_0", "call_1", "call_0", "call_0", "call_0"]);
    assert_eq!(
        called[4].1,
        json!({}),
        "arguments that aren't an object go back as {{}}"
    );
    let refused = last
        .messages
        .iter()
        .flat_map(|message| &message.content)
        .find_map(|part| match part {
            ContentPart::ToolResult(result) if result.name == "drop-tables" => Some(result.output.clone()),
            _ => None,
        })
        .expect("the unknown tool's result");
    assert!(refused.contains("not_found"), "{refused}");
    Ok(())
}

// A request that the provider takes as too large meets the same answer again, so the user hears why rather than to try
// again.
#[laravel::test]
async fn a_request_too_large_for_the_model_says_so(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let _provider = app
        .fake_assistant()
        .script([Reply::refusal(413, "Request too large for the model")]);

    app.halogen()
        .tenant(&forge)
        .assistant(&editor)
        .send("How many comments wait for review?")
        .await
        .assert_failed("The request is too large for the model.");
    Ok(())
}

// A provider's overload is asked again after a wait, which the stream tells the user before the answer.
#[laravel::test]
async fn a_wait_for_the_provider_shows_in_the_stream(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let _provider = app
        .fake_assistant()
        .script([Reply::refusal(503, "Overloaded"), Reply::text("The desk is clear.")]);

    app.halogen()
        .tenant(&forge)
        .assistant(&editor)
        .send("Is the desk clear?")
        .await
        .assert_waited(1)
        .assert_text("The desk is clear.");
    Ok(())
}

// Two panels at nested paths may keep their conversations in one table: the outer one prunes its own and its
// tenants', and none of the inner one's.
#[laravel::test]
async fn a_prune_leaves_the_conversations_of_a_panel_at_a_path_under_its_own(_app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let mut opened = Vec::new();
    for place in ["/admin", "/admin/1", "/admin/desk", "/admin/desk/1", "/administration"] {
        let id = ulid();
        let conversation = NewConversation {
            id: id.to_string(),
            title: "Hello".to_owned(),
            running_message_id: ulid().to_string(),
        };
        <Conversation as ConversationStore<User>>::create(&editor, place, conversation).await?;
        opened.push(id);
    }
    let later = laravel::now().checked_add(1.days())?.timestamp().to_string();

    let nested = ["/admin/desk".to_owned()];
    <Conversation as ConversationStore<User>>::prune("/admin", true, &nested, &later).await?;

    let mut left = Conversation::query()
        .filter(Conversation::id.is_in(opened))
        .pluck(Conversation::panel)
        .await?;
    left.sort();
    assert_eq!(left, ["/admin/desk", "/admin/desk/1", "/administration"]);
    Ok(())
}
