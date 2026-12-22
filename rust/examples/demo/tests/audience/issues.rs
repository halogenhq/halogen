//! The newsletter's issues: a wizard whose steps the server validates over Precognition on the
//! resource's own `store` and `update` routes (D29), a builder of heading, story and sponsor blocks,
//! whose stories pick the magazine's posts and whose one sponsor at most uploads its logo, the
//! editor's note, which greets each reader through its merge tags, the test send, and the send from
//! the View page, which runs on the queue.

use app::admin::actions::{SendIssue, SendIssueEmail, SendTestIssue};
use app::admin::resources::IssueResource;
use app::events::IssueReachedReaders;
use app::models::{
    HeadingBlock, Issue, IssuePolicy, IssueSection, IssueStatus, Leadable, Meetup, Post, Role, SponsorBlock,
    StoryBlock, Subscriber, SubscriberStatus, User,
};
use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};
use halogen::testing::FieldPath;
use halogen::testing::prelude::*;
use halogen::{Action, Notification, Status};
use laravel::broadcast;
use laravel::db::Json;
use laravel::foundation::Providers;
use laravel::http::client::Attachment;
use laravel::mail::{self, Message};
use laravel::model::{MorphType, create};
use laravel::notification;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::time::{Timestamp, ToSpan};
use serde_json::{Value, json};

use crate::support::{anvil, draft, forge, staff};

fn heading(content: &str) -> IssueSection {
    IssueSection::Heading(HeadingBlock {
        content: content.into(),
    })
}

fn story(title: &str) -> IssueSection {
    IssueSection::Story(StoryBlock {
        post_id: None,
        title: title.into(),
        summary: "What happened, in two lines.".into(),
        url: "https://theforge.example/posts/1".into(),
    })
}

/// A new issue's input, which the form requires, as a direct request sends it.
fn issue(number: i32, sections: Value) -> Value {
    json!({ "number": number, "subject": "Rust 1.92 lands", "status": "draft", "sections": sections })
}

/// A wizard step's request: a Precognition request that validates only `fields`.
fn step(request: TestRequest, user: &User, fields: &str) -> TestRequest {
    request
        .acting_as_past_challenge(user)
        .precognitive()
        .header("precognition-validate-only", fields)
}

/// The names of the fields that a JSON response's errors name, in order.
#[track_caller]
fn error_names(response: &TestResponse) -> Vec<String> {
    response.assert_status(422);
    let errors = response.json()["errors"].clone();
    errors.as_object().expect("the errors").keys().cloned().collect()
}

#[track_caller]
fn assert_invalid(response: &TestResponse, fields: &[&str]) {
    response
        .assert_header("precognition", "true")
        .assert_header_missing("precognition-success");
    let mut names = error_names(response);
    names.sort_unstable();
    assert_eq!(names, fields);
}

#[laravel::test]
async fn a_step_is_validated_alone_and_writes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let store = |input: Value| app.halogen().tenant(&forge).store_raw::<IssueResource>(input);

    let response = step(store(json!({ "subject": "" })), &editor, "number,subject").await;
    assert_invalid(&response, &["number", "subject"]);
    assert_eq!(
        response.json()["errors"]["subject"],
        json!(["The subject field is required."])
    );

    // The sections, which a later step asks for, aren't validated yet.
    let invalid_sections = json!([{ "type": "story", "data": { "title": "" } }]);
    step(store(issue(1, invalid_sections.clone())), &editor, "number,subject")
        .await
        .assert_successful_precognition();
    let response = step(store(issue(1, invalid_sections)), &editor, "number,subject,sections").await;
    assert_invalid(
        &response,
        &[
            "sections.0.data.summary",
            "sections.0.data.title",
            "sections.0.data.url",
        ],
    );
    // A scheduled issue needs its send time once the last step asks for it, which the page starts at
    // next Monday morning, and which the editor cleared.
    let scheduled = json!({ "number": 1, "subject": "Rust", "status": "scheduled", "send_at": null });
    assert_invalid(
        &step(store(scheduled.clone()), &editor, "number,subject,status,send_at").await,
        &["send_at"],
    );
    // Tracking is a yes or a no, which the page starts at no.
    let mut untracked = scheduled.clone();
    untracked["track_opens"] = Value::Null;
    let response = step(store(untracked), &editor, "track_opens").await;
    assert_invalid(&response, &["track_opens"]);
    assert_eq!(
        response.json()["errors"]["track_opens"],
        json!(["The track opens field is required."])
    );
    // A send time that no timestamp decodes from fills the field, but the save would refuse it.
    let mut someday = scheduled;
    someday["send_at"] = json!("someday");
    assert_invalid(
        &step(store(someday), &editor, "number,subject,status,send_at").await,
        &["send_at"],
    );
    assert_eq!(
        Issue::query().count().await?,
        0,
        "a Precognition request writes nothing"
    );

    // The last step submits as any save.
    store(issue(1, json!([])))
        .acting_as_past_challenge(&editor)
        .submitted_from(&app.halogen().tenant(&forge).create_url::<IssueResource>())
        .await
        .assert_redirect_contains("/edit");
    assert_eq!(Issue::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_step_is_authorized_first(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    step(
        app.halogen().tenant(&forge).store::<IssueResource>(FormData::new()),
        &author,
        "number",
    )
    .await
    .assert_status(403)
    .assert_header("precognition", "true")
    .assert_json_path("message", "The editors write the newsletter.");
    assert_eq!(Issue::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn an_edits_step_validates_without_saving_or_conflicting(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let saved = create!(Issue::factory() { subject: "Before" }).recycle(&forge).await?;
    let update = |subject: &str| {
        app.halogen().tenant(&forge).update::<IssueResource>(
            saved.id,
            FormData::new().set(Issue::subject, subject).version(json!("stale")),
        )
    };

    assert_invalid(&step(update(""), &editor, "subject").await, &["subject"]);
    step(update("After"), &editor, "subject")
        .await
        .assert_successful_precognition();
    assert_eq!(Issue::find_or_fail(saved.id).await?.subject, "Before");
    Ok(())
}

#[laravel::test]
async fn steps_are_throttled_but_saves_are_not(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    // The limit refills one step a second, so a slow run would earn the 61st back.
    app.freeze_time();
    let editor = staff(Role::Editor).await?;
    let store = || app.halogen().tenant(&forge).store::<IssueResource>(FormData::new());
    for _ in 0..60 {
        step(store(), &editor, "number").await.assert_status(422);
    }
    step(store(), &editor, "number")
        .await
        .assert_status(429)
        .assert_header("precognition", "true")
        .assert_header_present("retry-after");
    store()
        .acting_as_past_challenge(&editor)
        .submitted_from(&app.halogen().tenant(&forge).create_url::<IssueResource>())
        .await
        .assert_redirect_back_with_errors(&["number", "subject"]);
    Ok(())
}

#[laravel::test]
async fn a_story_is_one_of_the_magazines_posts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Ownership in practice").await?;
    draft(&editor, "Lifetimes, gently").await?;

    // The story's select searches the posts under the block field's path.
    let options = app
        .halogen()
        .tenant(&forge)
        .search("Ownership")
        .options::<IssueResource>(FieldPath::block(
            Issue::sections,
            IssueSection::story,
            StoryBlock::post_id,
        ))
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok()
        .json();
    assert_eq!(
        options,
        json!([{ "value": post.id.to_string(), "label": "Ownership in practice" }])
    );

    let mut chosen = story("Ownership in practice");
    if let IssueSection::Story(block) = &mut chosen {
        block.post_id = Some(post.id);
    }
    app.halogen()
        .tenant(&forge)
        .store::<IssueResource>(
            FormData::new()
                .set(Issue::number, 14)
                .set(Issue::subject, "Ownership")
                .set(Issue::sections, Json(vec![chosen.clone(), story("Rust 1.92")])),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_contains("/edit");
    let saved = Issue::first_where(Issue::number.eq(14)).await?.expect("created");
    assert_eq!(saved.sections.0, [chosen, story("Rust 1.92")]);

    // The edit page labels the posts that the stories chose, under the same path.
    app.halogen()
        .tenant(&forge)
        .edit::<IssueResource>(saved.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals(
            "optionLabels",
            json!({ "sections.story.post_id": [{ "value": post.id.to_string(), "label": "Ownership in practice" }] }),
        );

    // A story names a post that exists.
    let invalid = app
        .halogen()
        .tenant(&forge)
        .store_raw::<IssueResource>(issue(
            15,
            json!([
                { "type": "heading", "data": { "content": "This week" } },
                { "type": "story", "data": {
                    "post_id": post.id + 1_000,
                    "title": "Gone",
                    "summary": "What happened, in two lines.",
                    "url": "https://theforge.example/posts/1",
                } },
            ]),
        ))
        .acting_as_past_challenge(&editor)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&invalid), ["sections.1.data.post_id"]);
    Ok(())
}

/// An issue's create form whose sections open on a heading and a story of the post `post_id`.
fn draft_issue(post_id: i64) -> FormData<Issue> {
    FormData::new().set(Issue::number, 16).set(
        Issue::sections,
        Json(vec![
            IssueSection::Heading(HeadingBlock {
                content: "This week".to_owned(),
            }),
            IssueSection::Story(StoryBlock {
                post_id: Some(post_id),
                title: String::new(),
                summary: String::new(),
                url: String::new(),
            }),
        ]),
    )
}

#[laravel::test]
async fn a_story_fills_in_from_the_post_it_picks(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() {
        user: &editor,
        title: "Async Rust in production",
        excerpt: Some("What a year of Tokio taught one team.".to_owned()),
        canonical_url: Some("https://partners.example/async-rust".to_owned()),
    })
    .recycle(&forge)
    .await?;
    let issues = || app.halogen::<User>().tenant(&forge);
    let pick_post = |post_id: i64, index: usize| {
        issues()
            .form_state::<IssueResource>(draft_issue(post_id))
            .set_block_item(
                Issue::sections,
                index,
                IssueSection::story,
                StoryBlock::post_id,
                Some(post_id),
            )
            .acting_as_past_challenge(&editor)
    };

    pick_post(post.id, 1)
        .await
        .assert_ok()
        .assert_exact_json(json!({ "state": {
            "sections.1.data.title": "Async Rust in production",
            "sections.1.data.summary": "What a year of Tokio taught one team.",
            "sections.1.data.url": "https://partners.example/async-rust",
        } }));
    assert_eq!(Issue::query().count().await?, 0, "a live change writes nothing");

    // Another title's post fills nothing, and a path that names no live field of the item finds none.
    let theirs = create!(Post::factory() { user: &editor, title: "The Anvil's lead" })
        .recycle(&anvil().await?)
        .await?;
    pick_post(theirs.id, 1).await.assert_ok().assert_exact_json(json!({}));
    pick_post(post.id, 0).await.assert_not_found();
    issues()
        .form_state::<IssueResource>(draft_issue(post.id))
        .set_block_item(Issue::sections, 1, IssueSection::story, StoryBlock::title, "Async Rust")
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn an_issue_carries_one_sponsor_at_most_with_its_logo(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let editor = staff(Role::Editor).await?;
    let sponsor = |logo: Value| {
        json!({ "type": "sponsor", "data": {
            "name": "Ferris Hosting",
            "url": "https://ferris.example",
            "blurb": "Fast hosting",
            "logo": logo,
        } })
    };

    let twice = app
        .halogen()
        .tenant(&forge)
        .store_raw::<IssueResource>(issue(16, json!([sponsor(Value::Null), sponsor(Value::Null)])))
        .acting_as_past_challenge(&editor)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&twice), ["sections"]);
    assert_eq!(
        twice.json()["errors"]["sections"],
        json!(["The sections field holds at most 1 Sponsor block."])
    );

    let uploaded = app
        .halogen()
        .tenant(&forge)
        .upload::<IssueResource>(
            FieldPath::block(Issue::sections, IssueSection::sponsor, SponsorBlock::logo),
            Attachment::fake_image("ferris.png", 120, 40),
        )
        .acting_as_past_challenge(&editor)
        .await;
    let logo = uploaded.assert_upload_token();
    app.halogen()
        .tenant(&forge)
        .store_raw::<IssueResource>(issue(16, json!([heading("This week"), sponsor(json!(logo))])))
        .acting_as_past_challenge(&editor)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_contains("/edit");
    let saved = Issue::first_where(Issue::number.eq(16)).await?.expect("created");
    let Some(IssueSection::Sponsor(block)) = saved.sections.0.get(1) else {
        panic!("the sponsor block");
    };
    let path = block.logo.clone().expect("the sponsor's logo");
    assert!(path.starts_with("sponsors/") && path.ends_with(".png"), "{path}");
    public.assert_exists(&path).await;
    Ok(())
}

/// The editor's note as the editor writes it, greeting its reader by `tag`.
fn greeting(tag: &str, label: &str) -> String {
    format!(r#"<p>Hi <span data-type="mergeTag" data-id="{tag}">{{{{ {label} }}}}</span>, the release is here.</p>"#)
}

#[laravel::test]
async fn a_sent_issue_no_longer_changes(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let sent = create!(Issue::factory() { subject: "Sent", status: IssueStatus::Sent })
        .recycle(&forge)
        .await?;
    let edit = app.halogen().tenant(&forge).edit_url::<IssueResource>(sent.id);

    // The edit page shows the sent issue read-only, under the reason.
    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<IssueResource>(sent.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .resource::<IssueResource>();
    page.equals("resource.form.components.0.component", "Callout")
        .equals(
            "resource.form.components.0.heading",
            "This issue has been sent, so it can't change.",
        )
        .equals("resource.form.components.0.status", "warning")
        // The page offers no save to press, nor its shortcut.
        .equals("resource.form.locked", true)
        .assert_form_field_read_only(Issue::subject)
        .assert_form_field_read_only(Issue::send_at);

    // A save forced through all the same meets the lock, which the page then shows as a toast.
    app.halogen()
        .tenant(&forge)
        .update::<IssueResource>(
            sent.id,
            FormData::new()
                .set(Issue::subject, "Changed")
                .set(Issue::status, IssueStatus::Draft)
                .set(Issue::track_opens, false),
        )
        .acting_as_past_challenge(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "This issue has been sent, so it can't change.");
    assert_eq!(Issue::find_or_fail(sent.id).await?.subject, "Sent");

    // A draft opens as it always does.
    let draft = create!(Issue::factory() { status: IssueStatus::Draft })
        .recycle(&forge)
        .await?;
    app.halogen()
        .tenant(&forge)
        .edit::<IssueResource>(draft.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("resource.form.components.0.component", "Wizard")
        .missing("resource.form.locked");
    Ok(())
}

#[laravel::test]
async fn a_test_send_mails_the_issue_to_the_editor(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mail = mail::fake();
    let empty = create!(Issue::factory() { number: 1 }).recycle(&forge).await?;
    let ready = create!(Issue::factory() {
        number: 2,
        subject: "Rust 1.92 lands",
        intro: greeting("first_name", "First name"),
        sections: Json(vec![heading("This week"), story("Rust 1.92")]),
    })
    .recycle(&forge)
    .await?;

    let list = app
        .halogen()
        .tenant(&forge)
        .index::<IssueResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    list.assert_record_action_visible::<SendTestIssue>(ready.id)
        .equals(&format!("recordActions.{}.send-test-issue.disabled", empty.id), true)
        .missing(&format!("recordActions.{}.send-test-issue.disabled", ready.id));
    list.equals("resource.table.recordActions.0.name", "send-test-issue")
        .equals("resource.table.recordActions.0.view", "button");

    // An issue without a section has nothing to send.
    app.halogen()
        .tenant(&forge)
        .call_action::<IssueResource, SendTestIssue>(empty.id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    mail.assert_nothing_sent();

    app.halogen()
        .tenant(&forge)
        .call_action::<IssueResource, SendTestIssue>(ready.id, ())
        .acting_as_past_challenge(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, &format!("Test sent to {}.", editor.email));
    // The note greets the editor, as it will greet each reader.
    let first_name = editor.name.split_whitespace().next().expect("a name");
    mail.assert_sent_where::<Message>(|sent| {
        sent.has_to(&editor.email)
            && sent.subject() == "[Test] Rust 1.92 lands"
            && sent.html().is_some_and(|html| {
                html.contains(&format!("<p>Hi {first_name}, the release is here.</p>"))
                    && html.contains("<h2>This week</h2>")
            })
            && sent.text().is_some_and(|text| text.contains("Rust 1.92"))
    });

    // Writers read the newsletter but send no tests.
    let author = staff(Role::Author).await?;
    app.halogen()
        .tenant(&forge)
        .index::<IssueResource>()
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<SendTestIssue>(ready.id);
    app.halogen()
        .tenant(&forge)
        .call_action::<IssueResource, SendTestIssue>(ready.id, ())
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    Ok(())
}

/// The component of `form` named `name`, wherever its layouts hold it.
fn component<'a>(form: &'a Value, name: &str) -> Option<&'a Value> {
    match form {
        Value::Object(object) if object.get("name").and_then(Value::as_str) == Some(name) => Some(form),
        Value::Object(object) => object.values().find_map(|value| component(value, name)),
        Value::Array(items) => items.iter().find_map(|item| component(item, name)),
        _ => None,
    }
}

#[laravel::test]
#[cfg_attr(
    feature = "mysql",
    ignore = "InnoDB's full-text index finds committed rows alone, and each test runs in a transaction that never commits, until U49"
)]
async fn the_editor_picks_the_lead_article_from_the_posts_table(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory().published() { title: "Ownership, by the numbers" })
        .recycle(&forge)
        .await?;
    let issue = create!(Issue::factory() { subject: "This week", sections: Json(vec![heading("More")]) })
        .recycle(&forge)
        .await?;

    // The lead's record select opens the posts' table while its type is a post, and no table for a meetup.
    let edit = app
        .get(format!("/admin/forge/issues/{}/edit", issue.id))
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let form = edit.prop("resource.form").expect("the issue's form");
    let lead = component(form, "lead_id").expect("the lead's record select");
    assert_eq!(lead["typeModals"], json!({ "post": { "tableSelect": true } }));

    let table = app
        .get("/admin/forge/issues/fields/lead_id/table?parent=post&search=Ownership")
        .header("accept", "application/json")
        .acting_as_past_challenge(&editor)
        .await;
    table.assert_status(200);
    let table = table.json();
    assert_eq!(table["resource"]["slug"], "posts");
    assert_eq!(
        table["options"],
        json!([{ "value": post.id.to_string(), "label": "Ownership, by the numbers" }])
    );
    app.get("/admin/forge/issues/fields/lead_id/table?parent=meetup")
        .header("accept", "application/json")
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn an_issue_opens_its_email_with_the_post_or_the_meetup_it_leads_with(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory().published() { title: "Rust 1.92 in depth", excerpt: "What changed, and why." })
        .recycle(&forge)
        .await?;
    let starts_at: Timestamp = "2027-03-11T11:30:00Z".parse()?;
    let meetup = create!(Meetup::factory() { title: "Wasm night", starts_at: starts_at }).await?;
    let cancelled = create!(Meetup::factory() {
        title: "Wasm brunch",
        starts_at: starts_at,
        cancelled_at: Some(Timestamp::now()),
    })
    .await?;
    let issue = create!(Issue::factory() { subject: "This week", sections: Json(vec![heading("More")]) })
        .recycle(&forge)
        .await?;
    let edit = format!("/admin/forge/issues/{}/edit", issue.id);
    let save = |lead_type: MorphType<Leadable>, lead_id: i64| {
        app.halogen()
            .tenant(&forge)
            .update::<IssueResource>(
                issue.id,
                FormData::new()
                    .set(Issue::subject, "This week")
                    .set(Issue::status, IssueStatus::Draft)
                    .set(Issue::track_opens, false)
                    .set(Issue::lead_type, lead_type)
                    .set(Issue::lead_id, lead_id),
            )
            .acting_as_past_challenge(&editor)
            .submitted_from(&edit)
    };

    // A meetup that was called off leads nothing.
    let offered = app
        .get("/admin/forge/issues/fields/lead_id/options?parent=meetup&search=Wasm")
        .acting_as_past_challenge(&editor)
        .await
        .assert_options();
    assert_eq!(offered.len(), 1);
    assert_eq!(
        (offered[0].value.clone(), offered[0].description.as_deref()),
        (meetup.id.to_string(), Some("Thursday 11 March 2027, 18:30"))
    );
    save(MorphType::of::<Meetup>(), cancelled.id)
        .await
        .assert_redirect_back_with_errors(&["lead_id"]);

    let mail = mail::fake();
    for (lead_type, lead_id, shown) in [
        (
            MorphType::of::<Meetup>(),
            meetup.id,
            ["<h2>Wasm night</h2>", "Thursday 11 March 2027, 18:30"],
        ),
        (
            MorphType::of::<Post>(),
            post.id,
            ["\">Rust 1.92 in depth</a></h2>", "What changed, and why."],
        ),
    ] {
        save(lead_type, lead_id).await.assert_redirect();
        app.halogen()
            .tenant(&forge)
            .call_action::<IssueResource, SendTestIssue>(issue.id, ())
            .acting_as_past_challenge(&editor)
            .await
            .assert_redirect();
        mail.assert_sent_where::<Message>(|sent| {
            sent.html()
                .is_some_and(|html| shown.iter().all(|shown| html.contains(shown)))
        });
    }
    Ok(())
}

#[laravel::test]
async fn the_view_page_sends_the_issue_to_the_subscribed_readers_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mail = mail::fake();
    for (email, first_name, status, locale) in [
        ("ada@example.com", "Ada", SubscriberStatus::Subscribed, "en"),
        ("grace@example.com", "Grace", SubscriberStatus::Subscribed, "vi"),
        ("linus@example.com", "Linus", SubscriberStatus::Unsubscribed, "en"),
    ] {
        create!(Subscriber::factory() { email: email, first_name: first_name, status: status, locale: locale })
            .recycle(&forge)
            .await?;
    }
    let empty = create!(Issue::factory() { number: 1 }).recycle(&forge).await?;
    let ready = create!(Issue::factory() {
        number: 2,
        subject: "Rust 1.92 lands",
        preheader: Json(json!({ "en": "Plus: a year of Rust", "vi": "Thêm: một năm Rust" })),
        intro: greeting("first_name", "First name"),
        sections: Json(vec![heading("This week"), story("Rust 1.92")]),
    })
    .recycle(&forge)
    .await?;

    app.halogen()
        .tenant(&forge)
        .show::<IssueResource>(ready.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("headerActions.0.name", "send-test-issue")
        .equals("headerActions.1.name", "send-issue")
        .equals("headerActions.1.requiresConfirmation", true)
        .assert_header_action_visible::<SendIssue>()
        .missing("actionStates.send-issue.disabled");
    // An issue without a section has nothing to send.
    app.halogen()
        .tenant(&forge)
        .show::<IssueResource>(empty.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("actionStates.send-issue.disabled", true);

    let reach = |issue: i64| {
        app.halogen()
            .tenant(&forge)
            .show::<IssueResource>(issue)
            .acting_as_past_challenge(&editor)
    };
    reach(ready.id)
        .await
        .assert_halogen()
        .equals("headerWidgets.0.name", "issue-reach")
        .equals("widget:issue-reach.stats", json!([]));

    // The send runs on the queue, as does each reader's email, which the tests run at once, and tells the editor when
    // it's done.
    let notifications = notification::fake();
    let broadcasts = broadcast::fake();
    app.halogen()
        .tenant(&forge)
        .call_action::<IssueResource, SendIssue>(ready.id, ())
        .acting_as_past_challenge(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Info, "Send is running in the background.");
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        notification.title == "Sent to 2 readers." && notification.status == Status::Success
    });
    mail.assert_sent_times::<Message>(2);
    // Each reader's note greets them by their own name, under the preheader in their own language.
    for (email, first_name, preheader) in [
        ("ada@example.com", "Ada", "Plus: a year of Rust"),
        ("grace@example.com", "Grace", "Thêm: một năm Rust"),
    ] {
        mail.assert_sent_where::<Message>(|sent| {
            sent.has_to(email)
                && sent.subject() == "Rust 1.92 lands"
                && sent.html().is_some_and(|html| {
                    html.contains(&format!("<p>Hi {first_name}, the release is here.</p>")) && html.contains(preheader)
                })
        });
    }
    let sent = Issue::find_or_fail(ready.id).await?;
    assert_eq!(sent.status, IssueStatus::Sent);
    assert!(sent.sent_at.is_some());
    // The list and the issue's page follow the send by the issue's ID alone, on the title's channel.
    assert_eq!((sent.reached, sent.readers), (Some(2), Some(2)));
    broadcasts.assert_broadcasted_times::<IssueReachedReaders>(2);
    broadcasts.assert_broadcasted_where::<IssueReachedReaders>(|event| {
        event.channels == ["private-issues.forge"] && event.payload == json!({ "issue": ready.id })
    });
    reach(ready.id).await.assert_halogen().equals(
        "widget:issue-reach.stats",
        json!([{ "label": "Readers reached", "value": 2, "progress": { "maxValue": 2 } }]),
    );

    // A sent issue goes out once.
    app.halogen()
        .tenant(&forge)
        .show::<IssueResource>(ready.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .assert_header_action_hidden::<SendIssue>();
    app.halogen()
        .tenant(&forge)
        .call_action::<IssueResource, SendIssue>(ready.id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    mail.assert_sent_times::<Message>(2);

    // A reader's email of an issue that isn't sent fails, and goes to no one.
    let ada = Subscriber::query()
        .filter(Subscriber::email.eq("ada@example.com"))
        .first_or_fail()
        .await?;
    let refused = laravel::queue::dispatch_sync(SendIssueEmail {
        issue: empty.id,
        reader: ada.id,
    })
    .await
    .expect_err("a draft goes to no reader");
    assert!(
        refused
            .to_string()
            .contains("issue #1 hasn't been sent, so it goes to no reader"),
        "{refused}"
    );
    mail.assert_sent_times::<Message>(2);
    Ok(())
}

/// Two editors press Send on one issue at once, each run having read it before the other's write.
#[laravel::test]
async fn two_sends_of_one_issue_reach_each_reader_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mail = mail::fake();
    create!(Subscriber::factory() { email: "ada@example.com", status: SubscriberStatus::Subscribed })
        .recycle(&forge)
        .await?;
    let issue = create!(Issue::factory() { number: 1, sections: Json(vec![heading("This week")]) })
        .recycle(&forge)
        .await?;
    let (mut first, mut second) = (issue.clone(), issue);

    let refused = app
        .halogen::<User>()
        .tenant(&forge)
        .scope(async || {
            <SendIssue as Action<IssueResource>>::handle(&mut first, &editor, ()).await?;
            laravel::Result::Ok(<SendIssue as Action<IssueResource>>::handle(&mut second, &editor, ()).await)
        })
        .await?;
    assert_eq!(
        refused.err().map(|error| error.status().as_u16()),
        Some(403),
        "the second send finds the issue sent"
    );
    assert_eq!(first.status, IssueStatus::Sent);
    mail.assert_sent_times::<Message>(1);
    Ok(())
}

#[laravel::test]
async fn the_preheader_keeps_a_line_in_each_language_and_the_desk_finds_what_waits_for_one(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let draft = create!(Issue::factory() {
        number: 1,
        preheader: Json(json!({ "en": "Watch the stream again", "vi": "Xem lại buổi phát trực tiếp", "fr": "Revoir le direct" })),
    })
    .recycle(&forge)
    .await?;
    let translated = create!(Issue::factory() {
        number: 2,
        preheader: Json(json!({ "en": "Next week in Hanoi", "vi": "Tuần sau tại Hà Nội" })),
    })
    .recycle(&forge)
    .await?;

    // A blank Vietnamese line is removed, and a language that the panel doesn't offer keeps its line.
    app.halogen()
        .tenant(&forge)
        .update::<IssueResource>(
            draft.id,
            FormData::new()
                .set(Issue::subject, "Admin panels, type-safe")
                .set(
                    Issue::preheader,
                    Some(Json(json!({ "en": "Watch the stream again", "vi": " " }))),
                )
                .set(Issue::status, IssueStatus::Draft)
                .set(Issue::track_opens, false),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert_eq!(
        Issue::find_or_fail(draft.id).await?.preheader,
        Some(Json(
            json!({ "en": "Watch the stream again", "fr": "Revoir le direct" })
        ))
    );

    app.halogen()
        .tenant(&forge)
        .query([("filter[preheader]", "vi")])
        .index::<IssueResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([draft.id])
        .assert_can_not_see_table_records([translated.id]);
    Ok(())
}

#[laravel::test]
async fn the_issues_that_no_one_scheduled_come_first_either_way(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let now = Timestamp::now();
    create!(Issue::factory() { subject: "Sooner", status: IssueStatus::Scheduled, send_at: now + 24.hours() })
        .recycle(&forge)
        .await?;
    create!(Issue::factory() { subject: "Later", status: IssueStatus::Scheduled, send_at: now + 48.hours() })
        .recycle(&forge)
        .await?;
    create!(Issue::factory() { subject: "Unscheduled" })
        .recycle(&forge)
        .await?;

    let subjects = async |direction| -> Vec<String> {
        let page = app
            .halogen()
            .tenant(&forge)
            .sort(Issue::send_at, direction)
            .index::<IssueResource>()
            .acting_as_past_challenge(&editor)
            .await
            .assert_halogen();
        page.prop("records.data")
            .and_then(Value::as_array)
            .expect("the listed issues")
            .iter()
            .map(|issue| issue["subject"].as_str().expect("a subject").to_owned())
            .collect()
    };
    assert_eq!(subjects(SortDirection::Asc).await, ["Unscheduled", "Sooner", "Later"]);
    assert_eq!(subjects(SortDirection::Desc).await, ["Unscheduled", "Later", "Sooner"]);
    Ok(())
}

// A test runs on one connection, so the fixture below stands in for the send that races a save: the
// lock's check on the issue as the save first read it sends the issue, as a concurrent "Send" would.
// The save reads the issue again, locked, inside its transaction, and checks the lock again there.

#[halogen::resource(model = Issue, policy = IssuePolicy, without_tenant_scope, user = User, slug = "contested-issues")]
impl halogen::ResourceHooks for ContestedIssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((TextInput::new(Issue::subject).required(),))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::subject),))
    }

    async fn form_locked(issue: &Issue, _user: &User) -> Option<String> {
        let mut sending = Issue::find_or_fail(issue.id).await.expect("the issue");
        sending.update().status(IssueStatus::Sent).await.expect("the send");
        (issue.status == IssueStatus::Sent).then(|| "This issue has been sent, so it can't change.".to_owned())
    }
}

fn with_contested_issues() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<ContestedIssueResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_contested_issues)]
async fn a_save_without_a_version_checks_the_lock_again_once_it_holds_the_issue(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let issue = create!(Issue::factory() { subject: "Draft", status: IssueStatus::Draft })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .update::<ContestedIssueResource>(issue.id, FormData::new().set(Issue::subject, "Changed"))
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/contested-issues")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "This issue has been sent, so it can't change.");
    let issue = Issue::find_or_fail(issue.id).await?;
    assert_eq!((issue.subject.as_str(), issue.status), ("Draft", IssueStatus::Sent));
    Ok(())
}
