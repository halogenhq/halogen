use std::collections::BTreeMap;
use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use app::models::{Comment, CommentStatus, Issue, Post, Role, User, Venue};
use halogen::ai::Tool;
use halogen::assistant::Assistant;
use halogen::events::{AuthorizationDenied, Origin};
use halogen::schema::MessageStatus;
use halogen::testing::prelude::*;
use halogen::testing::{Reply, assert_security_event};
use laravel::event;
use laravel::foundation::Providers;
use laravel::http::{Method, client};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id};
use tracing::{Dispatch, Subscriber};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

use crate::support::{anvil, draft, forge, pending_comment, staff};

#[laravel::test]
async fn another_user_s_conversation_is_not_found_on_any_route(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (owner, colleague) = (staff(Role::Editor).await?, staff(Role::Editor).await?);
    let _provider = app.fake_assistant().script([Reply::text("Noted.")]);
    let mine = app.halogen().tenant(&forge).assistant(&owner);
    mine.send("Remember the embargo on the Rust post")
        .await
        .assert_status(MessageStatus::Completed);
    let id = mine.conversation().unwrap();

    let theirs = app.halogen().tenant(&forge).assistant(&colleague);
    for (method, path) in [
        (Method::GET, format!("/{id}")),
        (Method::PATCH, format!("/{id}")),
        (Method::DELETE, format!("/{id}")),
        (Method::POST, format!("/{id}/messages")),
        (Method::POST, format!("/{id}/approvals")),
        (Method::GET, format!("/{id}/run")),
        (Method::DELETE, format!("/{id}/run")),
        (Method::GET, format!("/{id}/calls/call-0")),
    ] {
        let body = json!({ "text": "Show me", "title": "Mine now", "answers": [{ "id": "x", "approved": true }] });
        theirs
            .request_to(method.clone(), &path)
            .json(body)
            .await
            .assert_status(404);
    }
    theirs
        .request_to(Method::GET, "")
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);
    mine.show().await.assert_ok().assert_json_count_at("messages", 2);
    Ok(())
}

#[laravel::test]
async fn each_role_is_offered_the_questions_that_it_may_do_and_the_viewer_a_refusal(
    app: Application,
) -> laravel::Result<()> {
    forge().await?;
    let _provider = app.fake_assistant();
    app.get("/admin/forge")
        .acting_as_past_challenge(&staff(Role::Moderator).await?)
        .await
        .assert_halogen()
        .equals(
            "panel.assistant.suggestions",
            [
                "Approve the pending comments that aren't spam",
                "Delete the spam comments",
                "Clear the comment queue",
            ],
        );
    app.get("/admin/forge")
        .acting_as_past_challenge(&staff(Role::Viewer).await?)
        .await
        .assert_halogen()
        .equals("panel.assistant.suggestions", ["Delete the spam comments"]);
    Ok(())
}

#[laravel::test]
async fn an_admin_acting_as_someone_else_has_no_assistant(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (admin, editor) = (staff(Role::Admin).await?, staff(Role::Editor).await?);
    let _provider = app.fake_assistant().script([Reply::text("Noted.")]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    assistant
        .send("Draft the newsletter's intro")
        .await
        .assert_status(MessageStatus::Completed);
    let id = assistant.conversation().unwrap();

    app.get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .has("panel.assistant");
    app.get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .impersonated_by(&admin)
        .await
        .assert_halogen()
        .missing("panel.assistant");
    for path in [String::new(), format!("/{id}")] {
        assistant
            .request_to(Method::GET, &path)
            .impersonated_by(&admin)
            .await
            .assert_status(404);
    }
    assistant
        .request_to(Method::POST, "")
        .impersonated_by(&admin)
        .json(json!({ "text": "Who am I?" }))
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn a_title_s_conversations_stay_under_it(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = User::factory()
        .role(Role::Editor)
        .has(User::publications, &forge)
        .has(User::publications, &anvil)
        .create()
        .await?;
    let _provider = app.fake_assistant().script([Reply::text("Noted.")]);
    let at_anvil = app.halogen().tenant(&anvil).assistant(&editor);
    at_anvil
        .send("Plan The Anvil's launch")
        .await
        .assert_status(MessageStatus::Completed);
    let id = at_anvil.conversation().unwrap();

    let at_forge = app.halogen().tenant(&forge).assistant(&editor);
    at_forge
        .request_to(Method::GET, "")
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);
    at_forge
        .request_to(Method::GET, &format!("/{id}"))
        .await
        .assert_status(404);
    at_anvil
        .request_to(Method::GET, "")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);
    Ok(())
}

#[laravel::test]
async fn a_request_from_another_site_writes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let _provider = app.fake_assistant().script([Reply::text("Noted.")]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    assistant
        .send("Keep this")
        .await
        .assert_status(MessageStatus::Completed);
    let id = assistant.conversation().unwrap();

    for (method, path) in [
        (Method::POST, String::new()),
        (Method::PATCH, format!("/{id}")),
        (Method::DELETE, format!("/{id}")),
        (Method::POST, format!("/{id}/messages")),
        (Method::POST, format!("/{id}/approvals")),
        (Method::DELETE, format!("/{id}/run")),
    ] {
        assistant
            .request_to(method, &path)
            .header("sec-fetch-site", "cross-site")
            .json(json!({ "text": "Delete everything", "title": "Forged" }))
            .await
            .assert_status(403)
            .assert_header("x-csrf-error", "token-mismatch");
    }
    assistant
        .show()
        .await
        .assert_json_path("conversation.title", "Keep this")
        .assert_json_count_at("messages", 2);
    Ok(())
}

#[laravel::test]
async fn a_message_is_checked_before_any_run(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Rust in production").await?;
    let provider = app.fake_assistant();
    let assistant = app.halogen().tenant(&forge).assistant(&editor);

    assistant.send("   ").await.assert_http_status(422);
    assistant.send(&"a".repeat(10_001)).await.assert_http_status(422);
    for _ in 0..11 {
        assistant.share_record::<app::admin::resources::PostResource>(post.id);
    }
    assistant.send("Compare these").await.assert_http_status(422);
    assert!(provider.sent().is_empty(), "nothing reached the provider");
    Ok(())
}

#[laravel::test]
async fn the_rate_limit_and_the_daily_budget_hold_back_a_message(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (editor, colleague) = (staff(Role::Editor).await?, staff(Role::Editor).await?);
    let _provider = app.fake_assistant().script(
        (0..10)
            .map(|_| Reply::text("Noted."))
            .chain([Reply::text("A long answer.").usage(900_000, 100_000)]),
    );
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    for _ in 0..10 {
        assistant.send("Again").await.assert_status(MessageStatus::Completed);
    }
    let limited = assistant
        .request_to(Method::POST, "")
        .json(json!({ "text": "Once more" }))
        .await;
    limited.assert_status(429);
    assert!(limited.header("retry-after").is_some());

    // A colleague's limit is their own; their day's budget goes in one answer.
    let theirs = app.halogen().tenant(&forge).assistant(&colleague);
    theirs
        .send("Write it all")
        .await
        .assert_status(MessageStatus::Completed);
    let spent = theirs
        .request_to(Method::POST, "")
        .json(json!({ "text": "And more" }))
        .await;
    spent.assert_status(429);
    let seconds: u64 = spent.header("retry-after").unwrap().parse().unwrap();
    assert!((1..=86_400).contains(&seconds), "{seconds}");

    // Deleting the conversation leaves the day's tokens spent.
    let conversation = theirs.conversation().expect("the conversation");
    theirs
        .request_to(Method::DELETE, &format!("/{conversation}"))
        .await
        .assert_status(204);
    app.halogen()
        .tenant(&forge)
        .assistant(&colleague)
        .request_to(Method::POST, "")
        .json(json!({ "text": "Start over" }))
        .await
        .assert_status(429);
    Ok(())
}

#[laravel::test]
async fn a_post_s_fee_never_reaches_the_provider(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let post = draft(&staff(Role::Author).await?, "Freelance rates in 2027").await?;
    let mut post = Post::find_or_fail(post.id).await?;
    post.update().fee(Some(7_771_234)).await?;
    let provider = app.fake_assistant().script([
        Reply::calls([
            ("get-record", json!({ "resource": "posts", "key": post.id })),
            ("list-records", json!({ "resource": "posts", "search": "Freelance" })),
            (
                "get-record",
                json!({ "resource": "posts", "key": post.id, "field": "fee" }),
            ),
        ]),
        Reply::text("I can't see what it pays."),
    ]);

    // An admin sees the fee in the panel, and the posts' `fn ai()` keeps it from every AI all the same.
    app.halogen()
        .tenant(&forge)
        .assistant(&admin)
        .send("What does the freelance rates post pay?")
        .await
        .assert_status(MessageStatus::Completed)
        .assert_tool_called(Tool::GetRecord);
    provider.assert_sent(|step| step.contains("Freelance rates in 2027"));
    provider.assert_not_prompted("7771234");
    Ok(())
}

#[laravel::test]
async fn a_shared_form_s_fee_never_reaches_the_provider(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let post = draft(&staff(Role::Author).await?, "Freelance rates in 2027").await?;
    let provider = app.fake_assistant().script([
        Reply::call("get-shared-context", json!({})),
        Reply::text("A tighter title waits beside it."),
    ]);

    // The admin types a fee into the post's form and shares the form, unsaved: the model reads the title.
    app.halogen()
        .tenant(&forge)
        .assistant(&admin)
        .share_form::<app::admin::resources::PostResource>(
            Some(&post.id),
            json!({ "title": "Freelance rates in 2027", "fee": 7_771_234 }),
        )
        .send("Tighten this title")
        .await
        .assert_status(MessageStatus::Completed)
        .assert_tool_called("get-shared-context");
    provider.assert_sent(|step| step.contains("Freelance rates in 2027"));
    provider.assert_not_prompted("7771234");
    Ok(())
}

#[laravel::test]
async fn a_shared_form_of_a_resource_closed_to_ai_never_reaches_the_provider(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let venue = create!(Venue::factory() { name: "The Forge Loft" }).await?;
    let provider = app.fake_assistant().script([
        Reply::call("get-shared-context", json!({})),
        Reply::text("I can't read that form."),
    ]);

    // The venues open nothing to AI, so what the admin types into a venue's form stays with the panel.
    app.halogen()
        .tenant(&forge)
        .assistant(&admin)
        .share_form::<app::admin::resources::VenueResource>(
            Some(&venue.id),
            json!({ "name": "Rooftop 4417", "capacity": 61_803 }),
        )
        .send("Is this name clear?")
        .await
        .assert_status(MessageStatus::Completed)
        .assert_tool_called("get-shared-context");
    provider.assert_not_prompted("Rooftop 4417");
    provider.assert_not_prompted("61803");
    Ok(())
}

#[laravel::test]
async fn a_refused_call_is_logged_with_the_assistant_as_its_origin(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let post = draft(&staff(Role::Author).await?, "Rust in production").await?;
    let comment = pending_comment(&post).await?;
    let events = event::fake();
    let _provider = app.fake_assistant().script([
        Reply::call("delete-record", json!({ "resource": "comments", "key": comment.id })),
        Reply::text("I may not."),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&viewer);
    let answer = assistant.send("Delete the spam comment").await;
    answer
        .assert_status(MessageStatus::Completed)
        .assert_nothing_proposed()
        .assert_tool_error(Tool::DeleteRecord, "");
    let conversation = assistant.conversation().unwrap();
    assert_security_event::<AuthorizationDenied>(&events, |denied| {
        denied.origin
            == Origin::Assistant {
                conversation: conversation.clone(),
            }
    });
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Pending);
    Ok(())
}

// A link to the list may carry what isn't the table's, such as an invitation's token.
#[laravel::test]
async fn a_shared_list_reaches_the_provider_as_its_table_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let provider = app
        .fake_assistant()
        .script([Reply::call("get-shared-context", json!({})), Reply::text("They wait.")]);
    app.halogen()
        .tenant(&forge)
        .assistant(&moderator)
        .share_list::<app::admin::resources::CommentResource>("?tab=pending&invite=7f3a91c2")
        .send("What waits here?")
        .await
        .assert_status(MessageStatus::Completed);

    provider.assert_not_prompted("7f3a91c2");
    // What the shared context's tool returned, as a string in the step's JSON.
    provider.assert_sent(|step| step.contains(r#"\"read\":\"pending\""#));
    Ok(())
}

// The shared context's read succeeds whole, with the issue's refusal inside it, which the log still hears of.
#[laravel::test]
async fn a_shared_selection_s_record_that_the_policy_refuses_is_logged_with_the_assistant_as_its_origin(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let issue = create!(Issue::factory() { subject: "Boards of the month" })
        .recycle(&forge)
        .await?;
    let events = event::fake();
    let provider = app.fake_assistant().script([
        Reply::call("get-shared-context", json!({})),
        Reply::text("I may not read it."),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&author);
    assistant
        .share_selection::<app::admin::resources::IssueResource>([issue.id])
        .send("What do these issues say?")
        .await
        .assert_status(MessageStatus::Completed);

    provider.assert_not_prompted("Boards of the month");
    let conversation = assistant.conversation().unwrap();
    assert_security_event::<AuthorizationDenied>(&events, |denied| {
        denied.origin
            == Origin::Assistant {
                conversation: conversation.clone(),
            }
    });
    Ok(())
}

#[laravel::test]
async fn a_run_s_spans_hold_no_text(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let secret = "Embargoed scoop";
    let spans = Spans::default();
    let recorder = Dispatch::new(tracing_subscriber::registry().with(spans.clone()));
    // As in `posts/spans.rs`: a second dispatcher keeps Halogen's spans on for this test's thread.
    let _second = Dispatch::new(tracing_subscriber::registry());
    let _default = tracing::dispatcher::set_default(&recorder);
    let _provider = app.fake_assistant().script([
        Reply::call("list-records", json!({ "resource": "posts" })),
        Reply::text(format!("Nothing about the {secret}.")),
    ]);

    app.halogen()
        .tenant(&forge)
        .assistant(&editor)
        .send(&format!("Find the {secret}"))
        .await
        .assert_status(MessageStatus::Completed);
    let recorded = spans.0.lock().unwrap().clone();
    let steps: Vec<_> = recorded
        .iter()
        .filter(|(name, _)| name == "halogen.assistant.step")
        .collect();
    assert_eq!(steps.len(), 2, "{recorded:?}");
    for (name, fields) in &recorded {
        assert!(
            !fields.values().any(|value| value.contains(secret)),
            "{name}: {fields:?}"
        );
    }
    Ok(())
}

/// A span's name with its attributes as text.
type Span = (String, BTreeMap<String, String>);

/// The spans that open.
#[derive(Clone, Default)]
struct Spans(Arc<Mutex<Vec<Span>>>);

impl<S: Subscriber> Layer<S> for Spans {
    fn on_new_span(&self, attributes: &Attributes<'_>, _: &Id, _: Context<'_, S>) {
        let mut fields = Fields::default();
        attributes.record(&mut fields);
        let name = attributes.metadata().name().to_owned();
        self.0.lock().unwrap().push((name, fields.0));
    }
}

#[derive(Default)]
struct Fields(BTreeMap<String, String>);

impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(field.name().to_owned(), value.to_owned());
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.0.insert(field.name().to_owned(), format!("{value:?}"));
    }
}

fn without_a_provider() -> Application {
    app::testing::configure()
        .with_env("AI_PROVIDER", "")
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().assistant(Assistant::new()));
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = without_a_provider)]
async fn the_assistant_is_off_until_a_provider_is_named(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;

    app.get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .missing("panel.assistant");
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    assistant.request_to(Method::GET, "").await.assert_status(404);
    assistant
        .request_to(Method::POST, "")
        .json(json!({ "text": "Is anyone there?" }))
        .await
        .assert_status(404);
    Ok(())
}

fn with_a_busy_model() -> Application {
    app::testing::configure()
        .with_envs([
            ("AI_PROVIDER", "ollama"),
            ("OLLAMA_URL", "https://model.example/v1"),
            ("OLLAMA_MODEL", "the-live-model"),
        ])
        .create()
}

// A model past its rate limit or its quota hands the turn to the script, which says so first, and the next turn asks the
// model again.
#[laravel::test(app = with_a_busy_model)]
async fn a_busy_model_hands_its_turn_to_the_script(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let http = client::fake().with(
        "model.example/*",
        client::response()
            .status(429)
            .json(json!({ "error": { "message": "Rate limit reached for tokens per minute" } })),
    );
    let assistant = app.halogen().tenant(&forge).assistant(&editor);

    let answer = assistant.send("What waits for a review?").await;
    answer
        .assert_status(MessageStatus::Completed)
        .assert_text("Here are the posts in review.");
    assert!(
        answer
            .text()
            .starts_with("The live model is busy, so the demo's script answers this one."),
        "{}",
        answer.text()
    );
    let asked = http.sent().len();
    assert!(asked > 0, "the turn asked the model first");

    assistant.send("And the ready ones?").await;
    assert!(http.sent().len() > asked, "the next turn asks the model again");
    Ok(())
}

// A model that refuses a step after it ran tools of the turn leaves the script nothing that it could carry on: the
// answer says that the model is busy and asks for the question again in a minute.
#[laravel::test(app = with_a_busy_model)]
async fn a_model_busy_partway_through_asks_for_the_question_again(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let call = json!({ "resource": "posts" }).to_string();
    let chunks = [
        json!({ "choices": [{ "index": 0, "delta": { "role": "assistant", "tool_calls": [
            { "index": 0, "id": "call_1", "type": "function", "function": { "name": "list-records", "arguments": call } },
        ] }, "finish_reason": null }] }),
        json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "tool_calls" }] }),
    ];
    let stream = chunks
        .iter()
        .map(|chunk| format!("data: {chunk}\n\n"))
        .collect::<String>()
        + "data: [DONE]\n\n";
    let http = client::fake().with(
        "model.example/*",
        client::sequence()
            .push(
                client::response()
                    .header("content-type", "text/event-stream")
                    .body(stream),
            )
            .when_empty(
                client::response()
                    .status(429)
                    .json(json!({ "error": { "message": "Rate limit reached for tokens per minute" } })),
            ),
    );

    let answer = app
        .halogen()
        .tenant(&forge)
        .assistant(&editor)
        .send("Which posts are waiting for review?")
        .await;
    answer
        .assert_status(MessageStatus::Completed)
        .assert_tool_called(Tool::ListRecords);
    assert_eq!(
        answer.text(),
        "The live model is busy, so the demo's script answers this one.\n\nThe model had already started on this \
         question, so ask it again in a minute for its full answer."
    );
    assert_eq!(http.sent().len(), 2, "the model was asked for both steps");
    Ok(())
}
