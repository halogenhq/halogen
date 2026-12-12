//! The newsletter's issues: a wizard whose steps the server validates over Precognition on the
//! resource's own `store` and `update` routes (D29), a builder of heading, story and sponsor blocks,
//! whose stories pick the magazine's posts and whose one sponsor at most uploads its logo, the
//! editor's note, which greets each reader through its merge tags, the test send, and the send from
//! the View page, which runs on the queue.

use app::admin::actions::{SendIssue, SendTestIssue};
use app::admin::resources::IssueResource;
use app::models::{
    HeadingBlock, Issue, IssuePolicy, IssueSection, IssueStatus, Post, Role, StoryBlock, Subscriber, SubscriberStatus,
    User, Visibility,
};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Notification, ResourceWrites, Status};
use laravel::db::Json;
use laravel::http::client::Attachment;
use laravel::mail::{self, Message};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::time::{Timestamp, ToSpan, civil};
use laravel::{notification, queue};
use serde_json::{Map, Value, json};

use crate::support::ActingAsStaff;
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
        .acting_as_staff(user)
        .header("accept", "application/json")
        .header("precognition", "true")
        .header("precognition-validate-only", fields)
}

#[track_caller]
fn assert_valid(response: &TestResponse) {
    response
        .assert_no_content()
        .assert_header("precognition", "true")
        .assert_header("precognition-success", "true");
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
async fn an_issue_is_composed_in_three_steps(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<IssueResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    create
        .equals("resource.form.components.0.component", "Wizard")
        // An issue that exists has been through every step, so its edit page opens any of them.
        .equals("resource.form.components.0.skippableOn", json!(["edit"]))
        .equals("resource.form.components.0.children.0.label", "Compose")
        .equals("resource.form.components.0.children.0.key", "compose")
        .equals("resource.form.components.0.children.0.icon", "pen-line")
        .equals(
            "resource.form.components.0.children.0.description",
            "The subject line and the editor's note.",
        )
        .equals("resource.form.components.0.children.1.label", "Sections")
        .equals("resource.form.components.0.children.1.key", "sections")
        .equals("resource.form.components.0.children.2.label", "Schedule")
        .equals("resource.form.components.0.children.2.key", "schedule")
        .equals("resource.form.components.0.children.2.children.0.component", "Callout")
        .equals("resource.form.components.0.children.2.children.0.status", "warning")
        .equals(
            "resource.form.components.0.children.2.children.1.component",
            "UnorderedList",
        )
        .missing("resource.table.createAnother");
    assert_eq!(create.form_field("track_opens")["component"], json!("ToggleButtons"));
    assert_eq!(create.form_field("track_opens")["default"], json!(false));
    assert_eq!(create.form_field("send_at")["timezone"], json!("Asia/Ho_Chi_Minh"));
    // The list reads the send time in the zone that the form sets it in.
    create
        .equals("resource.table.columns.3.name", "send_at")
        .equals("resource.table.columns.3.timezone", "Asia/Ho_Chi_Minh");

    // An issue keeps its number.
    let saved = create!(Issue::factory() { number: 7 }).recycle(&forge).await?;
    app.halogen()
        .tenant(&forge)
        .edit::<IssueResource>(saved.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_form_field_disabled("number");
    Ok(())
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
    assert_valid(&step(store(issue(1, invalid_sections.clone())), &editor, "number,subject").await);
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
        .acting_as_staff(&editor)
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
    assert_valid(&step(update("After"), &editor, "subject").await);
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
        .acting_as_staff(&editor)
        .submitted_from(&app.halogen().tenant(&forge).create_url::<IssueResource>())
        .await
        .assert_redirect_back_with_errors(&["number", "subject"]);
    Ok(())
}

#[laravel::test]
async fn the_builder_describes_each_block_to_the_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let create = app
        .halogen()
        .tenant(&forge)
        .create::<IssueResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    let sections = create.form_field("sections");
    assert_eq!(
        (
            &sections["component"],
            &sections["default"],
            &sections["addActionLabel"]
        ),
        (&json!("Builder"), &json!([]), &json!("Add a section"))
    );
    assert_eq!(
        (&sections["maxItems"], &sections["cloneable"], &sections["collapsed"]),
        (&json!(20), &json!(true), &json!(true))
    );
    assert_eq!(
        (&sections["addBetween"], &sections["requiresDeleteConfirmation"]),
        (&json!(true), &json!(true)),
        "a late story goes in between two sections, and a written one is deleted once confirmed"
    );
    let blocks: Vec<_> = sections["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| (block["name"].as_str().unwrap(), block["label"].as_str().unwrap()))
        .collect();
    assert_eq!(
        blocks,
        [("heading", "Heading"), ("story", "Story"), ("sponsor", "Sponsor")]
    );
    let icons: Vec<_> = sections["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| &block["icon"])
        .collect();
    assert_eq!(
        icons,
        [&json!("heading-2"), &json!("newspaper"), &json!("badge-dollar-sign")]
    );
    assert_eq!(sections["blockIcons"], json!(true));
    assert_eq!(sections["blocks"][2]["maxItems"], json!(1));
    assert_eq!(sections["blocks"][0]["children"][0]["hiddenLabel"], json!(true));
    let story_fields: Vec<_> = sections["blocks"][1]["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|child| child["name"].as_str().unwrap())
        .collect();
    assert_eq!(story_fields, ["post_id", "title", "summary", "url"]);
    assert_eq!(
        sections["blocks"][1]["children"][0]["relationship"]["titleAttribute"],
        "title"
    );
    Ok(())
}

#[laravel::test]
async fn the_builder_writes_its_blocks_in_order_and_the_edit_page_shows_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    app.halogen()
        .tenant(&forge)
        .store::<IssueResource>(
            FormData::new()
                .set(Issue::number, 12)
                .set(Issue::subject, "Rust 1.92 lands")
                .set(Issue::sections, Json(vec![heading("This week"), story("Rust 1.92")])),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    let saved = Issue::first_where(Issue::number.eq(12)).await?.expect("created");
    assert_eq!(saved.sections.0, [heading("This week"), story("Rust 1.92")]);

    app.halogen()
        .tenant(&forge)
        .edit::<IssueResource>(saved.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("record.sections.0.type", "heading")
        .equals("record.sections.1.data.title", "Rust 1.92");

    // A reordered list, whose blocks send a key their form doesn't hold.
    app.halogen()
        .tenant(&forge)
        .update_raw::<IssueResource>(
            saved.id,
            json!({ "subject": "Rust 1.92 lands", "status": "draft", "track_opens": true, "sections": [
                {
                    "type": "story",
                    "data": {
                        "title": "Rust 1.92",
                        "summary": "What happened, in two lines.",
                        "url": "https://theforge.example/posts/1",
                        "clicks": 3,
                    },
                },
                { "type": "heading", "data": { "content": "This week" } },
            ] }),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(app.halogen().tenant(&forge).edit_url::<IssueResource>(saved.id));
    assert_eq!(
        Issue::find_or_fail(saved.id).await?.sections.0,
        [story("Rust 1.92"), heading("This week")]
    );
    Ok(())
}

#[laravel::test]
async fn each_block_is_validated_with_its_type_form_and_its_errors_name_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let invalid = app
        .halogen()
        .tenant(&forge)
        .store_raw::<IssueResource>(issue(
            3,
            json!([
                { "type": "heading", "data": { "content": "This week" } },
                { "type": "sponsor", "data": { "name": "", "url": "not a url", "blurb": "Fast hosting" } },
                { "type": "poll", "data": {} },
            ]),
        ))
        .acting_as_staff(&editor)
        .header("accept", "application/json")
        .await;
    assert_eq!(
        error_names(&invalid),
        ["sections.1.data.name", "sections.1.data.url", "sections.2"]
    );
    assert_eq!(
        invalid.json()["errors"]["sections.1.data.name"],
        json!(["The name field is required."])
    );
    assert_eq!(Issue::query().count().await?, 0, "nothing is written");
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
        .options::<IssueResource>("sections.story.post_id")
        .acting_as_staff(&editor)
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
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    let saved = Issue::first_where(Issue::number.eq(14)).await?.expect("created");
    assert_eq!(saved.sections.0, [chosen, story("Rust 1.92")]);

    // The edit page labels the posts that the stories chose, under the same path.
    app.halogen()
        .tenant(&forge)
        .edit::<IssueResource>(saved.id)
        .acting_as_staff(&editor)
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
        .acting_as_staff(&editor)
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
            .acting_as_staff(&editor)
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
        .acting_as_staff(&editor)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_public_storys_address_is_its_page_on_the_website(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory().published() {
        publication: &forge,
        user: &editor,
        title: "Async Rust in production",
        canonical_url: Some("https://partners.example/async-rust".to_owned()),
    })
    .await?;
    let filled = app
        .halogen::<User>()
        .tenant(&forge)
        .form_state::<IssueResource>(draft_issue(post.id))
        .set_block_item(
            Issue::sections,
            1,
            IssueSection::story,
            StoryBlock::post_id,
            Some(post.id),
        )
        .acting_as_staff(&editor)
        .await
        .assert_ok()
        .json();
    let url = filled["state"]["sections.1.data.url"]
        .as_str()
        .expect("the story's address")
        .to_owned();
    let path = format!("/{}/posts/{}", forge.slug, post.slug);
    assert!(
        url.ends_with(&path),
        "the story links to the post's page, not where it first ran: {url}"
    );

    // Anyone reads the page; a draft, a members' post and another title's address are not found.
    let page = app.get(path.as_str()).await;
    page.assert_ok();
    assert!(
        page.text().contains("<h1>Async Rust in production</h1>"),
        "{}",
        page.text()
    );
    let draft = create!(Post::factory() { publication: &forge, user: &editor, title: "Unfinished" }).await?;
    let members = create!(Post::factory().published() {
        publication: &forge,
        user: &editor,
        title: "For members",
        visibility: Visibility::Members,
    })
    .await?;
    let anvil = anvil().await?;
    for hidden in [
        format!("/{}/posts/{}", forge.slug, draft.slug),
        format!("/{}/posts/{}", forge.slug, members.slug),
        format!("/{}/posts/{}", anvil.slug, post.slug),
    ] {
        app.get(hidden.as_str()).await.assert_not_found();
    }
    Ok(())
}

#[laravel::test]
async fn a_post_is_on_the_website_from_its_publication_time_through_its_last_day(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    app.travel_to("2026-12-10T09:00:00Z".parse::<Timestamp>().expect("an instant"));
    let post = async |title: &str, published_at: &str, expires_on: &str| {
        create!(Post::factory().published() {
            publication: &forge,
            user: &editor,
            title,
            published_at: published_at.parse::<Timestamp>().expect("an instant"),
            expires_on: expires_on.parse::<civil::Date>().expect("a date"),
        })
        .await
    };
    let scheduled = post("Rust 2027 preview", "2026-12-11T01:00:00Z", "2027-01-31").await?;
    let running = post("Ticket offer", "2026-12-01T01:00:00Z", "2026-12-10").await?;
    let expired = post("Early bird offer", "2026-11-01T01:00:00Z", "2026-12-09").await?;
    let page = |post: &Post| format!("/{}/posts/{}", forge.slug, post.slug);

    // A post shows on its last day, and not before its publication time or after its last day.
    app.get(page(&running).as_str()).await.assert_ok();
    app.get(page(&scheduled).as_str()).await.assert_not_found();
    app.get(page(&expired).as_str()).await.assert_not_found();

    // Once its time has come, the scheduled post shows; the next day, the offer that ended is gone.
    app.travel_to("2026-12-11T01:00:00Z".parse::<Timestamp>().expect("an instant"));
    app.get(page(&scheduled).as_str()).await.assert_ok();
    app.get(page(&running).as_str()).await.assert_not_found();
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
        .acting_as_staff(&editor)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&twice), ["sections"]);
    assert_eq!(
        twice.json()["errors"]["sections"],
        json!(["The sections field holds at most 1 Sponsor block."])
    );

    let uploaded = app
        .post("/admin/forge/uploads")
        .acting_as_staff(&editor)
        .header("accept", "application/json")
        .form([("resource", "issues"), ("field", "sections.sponsor.logo")])
        .attach("file", Attachment::fake_image("ferris.png", 120, 40))
        .await;
    uploaded.assert_ok();
    let logo = uploaded.json()["token"]
        .as_str()
        .expect("the upload's token")
        .to_owned();
    app.halogen()
        .tenant(&forge)
        .store_raw::<IssueResource>(issue(16, json!([heading("This week"), sponsor(json!(logo))])))
        .acting_as_staff(&editor)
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
async fn the_editors_note_greets_each_reader_through_its_merge_tags(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<IssueResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    let field = create.form_field("intro");
    assert_eq!(field["component"], json!("RichEditor"));
    assert_eq!(
        field["mergeTags"],
        json!([{ "name": "first_name", "label": "First name" }, { "name": "email", "label": "Email" }])
    );
    let tools = field["toolbarButtons"].to_string();
    assert!(tools.contains("mergeTags") && !tools.contains("table"), "{tools}");

    // A tag that isn't the reader's, and a script, never reach a reader.
    app.halogen().tenant(&forge)
        .store_raw::<IssueResource>(json!({
            "number": 5,
            "subject": "WebAssembly",
            "status": "draft",
            "intro": format!(
                r#"{}<p onclick="track()"><span data-type="mergeTag" data-id="password">{{{{ password }}}}</span></p><script>x()</script>"#,
                greeting("first_name", "First name")
            ),
        }))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    let saved = Issue::first_where(Issue::number.eq(5)).await?.expect("created");
    assert_eq!(
        saved.intro,
        Some(format!(
            "{}<p><span>{{{{ password }}}}</span></p>",
            greeting("first_name", "First name")
        ))
    );
    Ok(())
}

#[laravel::test]
async fn a_create_lands_on_the_issues_edit_page_and_a_save_stays_there(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let store = |number: i32| {
        app.halogen()
            .tenant(&forge)
            .store::<IssueResource>(FormData::new().set(Issue::number, number).set(Issue::subject, "Rust"))
            .acting_as_staff(&editor)
    };

    let response = store(1).await;
    let first = Issue::first_where(Issue::number.eq(1)).await?.expect("created");
    response.assert_redirect_to(app.halogen().tenant(&forge).edit_url::<IssueResource>(first.id));
    let page = store(2).follow_redirects().await;
    let second = Issue::first_where(Issue::number.eq(2)).await?.expect("created");
    page.assert_halogen()
        .component("Halogen/Resources/Edit")
        .equals("record.id", second.id)
        .assert_notified(Status::Success, "Issue created");

    app.halogen()
        .tenant(&forge)
        .update::<IssueResource>(
            second.id,
            FormData::new()
                .set(Issue::subject, "Rust again")
                .set(Issue::status, IssueStatus::Draft)
                .set(Issue::track_opens, false),
        )
        .acting_as_staff(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .equals("record.subject", "Rust again")
        .assert_notified(Status::Success, "Issue saved");
    Ok(())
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
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    page.equals("resource.form.components.0.component", "Callout")
        .equals(
            "resource.form.components.0.heading",
            "This issue has been sent, so it can't change.",
        )
        .equals("resource.form.components.0.status", "warning")
        // The page offers no save to press, nor its shortcut.
        .equals("resource.form.locked", true)
        .assert_form_field_read_only("subject")
        .assert_form_field_read_only("send_at");

    // A save forced through all the same meets the lock, which the page then shows as a toast.
    let input = Map::from_iter([("subject".to_owned(), json!("Changed"))]);
    let forced = app
        .halogen::<User>()
        .tenant(&forge)
        .scope(async || {
            IssueResource::new()
                .update(&editor, &sent.id.to_string(), input, &[], false)
                .await
        })
        .await;
    assert_eq!(forced.err().map(|error| error.status().as_u16()), Some(409));

    app.halogen()
        .tenant(&forge)
        .update::<IssueResource>(
            sent.id,
            FormData::new()
                .set(Issue::subject, "Changed")
                .set(Issue::status, IssueStatus::Draft)
                .set(Issue::track_opens, false),
        )
        .acting_as_staff(&editor)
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
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("resource.form.components.0.component", "Wizard")
        .missing("resource.form.locked");
    Ok(())
}

#[laravel::test]
async fn only_the_mailing_marks_an_issue_sent(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let draft = create!(Issue::factory() { subject: "Draft", status: IssueStatus::Draft })
        .recycle(&forge)
        .await?;
    let edit = app.halogen().tenant(&forge).edit_url::<IssueResource>(draft.id);

    // The status shows every step of the issue's way, and the last one can't be chosen.
    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<IssueResource>(draft.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    let status = page.form_field("status");
    assert_eq!(status["component"], json!("Radio"));
    assert_eq!(
        status["options"],
        json!([
            { "value": "draft", "label": "Draft" },
            { "value": "scheduled", "label": "Scheduled" },
            { "value": "sent", "label": "Sent" },
        ])
    );
    assert_eq!(status["disabledOptions"], json!(["sent"]));

    // A request that sends it anyway is refused.
    app.halogen()
        .tenant(&forge)
        .update::<IssueResource>(
            draft.id,
            FormData::new()
                .set(Issue::subject, "Draft")
                .set(Issue::status, IssueStatus::Sent)
                .set(Issue::track_opens, false),
        )
        .acting_as_staff(&editor)
        .submitted_from(&edit)
        .await
        .assert_redirect_back_with_errors(&["status"]);
    assert_eq!(Issue::find_or_fail(draft.id).await?.status, IssueStatus::Draft);
    Ok(())
}

#[laravel::test]
async fn a_new_issue_is_scheduled_for_next_monday_morning_in_hanoi(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let page = |at: &str| {
        app.travel_to(at.parse::<Timestamp>().expect("an instant"));
        app.halogen()
            .tenant(&forge)
            .create::<IssueResource>()
            .acting_as_staff(&editor)
    };

    // A Friday in Hanoi, and a Monday, whose issue has gone out by then.
    for (now, monday) in [
        ("2026-12-04T10:00:00Z", "2026-12-07T01:00:00Z"),
        ("2026-12-07T03:00:00Z", "2026-12-14T01:00:00Z"),
    ] {
        let page = page(now).await.assert_halogen();
        assert_eq!(page.form_field("send_at")["default"], json!(monday), "{now}");
        assert_eq!(page.form_field("send_at")["withoutSeconds"], json!(true));
    }
    Ok(())
}

#[laravel::test]
async fn an_issue_is_scheduled_for_a_time_to_come(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    // Monday, 10:00 in Hanoi: this morning's issue time has passed, and next Monday's is to come.
    app.travel_to("2026-12-07T03:00:00Z".parse::<Timestamp>().expect("an instant"));
    let schedule = |send_at: &str| {
        let input = json!({ "number": 1, "subject": "Rust", "status": "scheduled", "send_at": send_at });
        step(
            app.halogen().tenant(&forge).store_raw::<IssueResource>(input),
            &editor,
            "send_at",
        )
    };

    let response = schedule("2026-12-07T01:00:00Z").await;
    assert_invalid(&response, &["send_at"]);
    assert_eq!(
        response.json()["errors"]["send_at"],
        json!(["The send at field must be a date after now."])
    );
    assert_valid(&schedule("2026-12-14T01:00:00Z").await);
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
        .acting_as_staff(&editor)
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
        .acting_as_staff(&editor)
        .await
        .assert_forbidden();
    mail.assert_nothing_sent();

    app.halogen()
        .tenant(&forge)
        .call_action::<IssueResource, SendTestIssue>(ready.id, ())
        .acting_as_staff(&editor)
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
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<SendTestIssue>(ready.id);
    app.halogen()
        .tenant(&forge)
        .call_action::<IssueResource, SendTestIssue>(ready.id, ())
        .acting_as_staff(&author)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_view_page_sends_the_issue_to_the_subscribed_readers_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mail = mail::fake();
    for (email, first_name, status) in [
        ("ada@example.com", "Ada", SubscriberStatus::Subscribed),
        ("grace@example.com", "Grace", SubscriberStatus::Subscribed),
        ("linus@example.com", "Linus", SubscriberStatus::Unsubscribed),
    ] {
        create!(Subscriber::factory() { email: email, first_name: first_name, status: status })
            .recycle(&forge)
            .await?;
    }
    let empty = create!(Issue::factory() { number: 1 }).recycle(&forge).await?;
    let ready = create!(Issue::factory() {
        number: 2,
        subject: "Rust 1.92 lands",
        intro: greeting("first_name", "First name"),
        sections: Json(vec![heading("This week"), story("Rust 1.92")]),
    })
    .recycle(&forge)
    .await?;

    app.halogen()
        .tenant(&forge)
        .show::<IssueResource>(ready.id)
        .acting_as_staff(&editor)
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
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("actionStates.send-issue.disabled", true);

    // The send runs on the queue, which the tests run at once, and tells the editor when it's done.
    let notifications = notification::fake();
    app.halogen()
        .tenant(&forge)
        .call_action::<IssueResource, SendIssue>(ready.id, ())
        .acting_as_staff(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Info, "Send is running in the background.");
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        notification.title == "Sent to 2 readers." && notification.status == Status::Success
    });
    mail.assert_queued_times::<Message>(2);
    // Each reader's note greets them by their own name.
    for (email, first_name) in [("ada@example.com", "Ada"), ("grace@example.com", "Grace")] {
        mail.assert_queued_where::<Message>(|queued| {
            queued.has_to(email)
                && queued.subject() == "Rust 1.92 lands"
                && queued
                    .html()
                    .is_some_and(|html| html.contains(&format!("<p>Hi {first_name}, the release is here.</p>")))
        });
    }
    let sent = Issue::find_or_fail(ready.id).await?;
    assert_eq!(sent.status, IssueStatus::Sent);
    assert!(sent.sent_at.is_some());

    // A sent issue goes out once.
    app.halogen()
        .tenant(&forge)
        .show::<IssueResource>(ready.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_header_action_hidden::<SendIssue>();
    app.halogen()
        .tenant(&forge)
        .call_action::<IssueResource, SendIssue>(ready.id, ())
        .acting_as_staff(&editor)
        .await
        .assert_forbidden();
    mail.assert_queued_times::<Message>(2);
    Ok(())
}

/// Sending reaches every reader on the list, so it runs off the request: the editor's page answers
/// before a single email is queued, and the job sends the issue as the editor.
#[laravel::test]
async fn an_issue_is_sent_on_the_queue_off_the_editors_request(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    create!(Subscriber::factory() { email: "ada@example.com", status: SubscriberStatus::Subscribed })
        .recycle(&forge)
        .await?;
    let ready = create!(Issue::factory() { sections: Json(vec![heading("This week")]) })
        .recycle(&forge)
        .await?;
    let queue = queue::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<IssueResource, SendIssue>(ready.id, ())
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    queue.assert_action_queued::<SendIssue>().assert_bulk_batch(1);
    assert_eq!(
        Issue::find_or_fail(ready.id).await?.status,
        IssueStatus::Draft,
        "the job sends it"
    );

    let (jobs, finished) = queue.queued_run::<IssueResource, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    let notifications = notification::fake();
    app.callback(finished).finally().await?;
    assert_eq!(Issue::find_or_fail(ready.id).await?.status, IssueStatus::Sent);
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        notification.title == "Sent to 1 reader."
    });
    Ok(())
}

#[laravel::test]
async fn only_the_editors_send_an_issue(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    // A writer opens no issue's page, and a run of their own is refused.
    let author = staff(Role::Author).await?;
    let ready = create!(Issue::factory() { sections: Json(vec![heading("This week")]) })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<IssueResource, SendIssue>(ready.id, ())
        .acting_as_staff(&author)
        .await
        .assert_forbidden();
    assert_eq!(Issue::find_or_fail(ready.id).await?.status, IssueStatus::Draft);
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
            .acting_as_staff(&editor)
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
impl ContestedIssueResource {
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

#[laravel::test]
async fn a_save_without_a_version_checks_the_lock_again_once_it_holds_the_issue(
    _app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let issue = create!(Issue::factory() { subject: "Draft", status: IssueStatus::Draft })
        .recycle(&forge)
        .await?;
    let mut input = Map::new();
    input.insert("subject".to_owned(), json!("Changed"));

    let updated = ContestedIssueResource::new()
        .update(&editor, &issue.id.to_string(), input, &[], false)
        .await;
    assert_eq!(updated.err().map(|error| error.status().as_u16()), Some(409));
    let issue = Issue::find_or_fail(issue.id).await?;
    assert_eq!((issue.subject.as_str(), issue.status), ("Draft", IssueStatus::Sent));
    Ok(())
}
