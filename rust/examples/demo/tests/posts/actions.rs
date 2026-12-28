//! The posts' record actions: `Publish` with its modal and its "Schedule instead", the row menu of
//! "Feature" and "Change author" in its Editorial section, "Open original", and "Add comment", which
//! only staff who moderate comments see, the modals that open on the record, Precognition on their
//! endpoint, their rate limits, and runs that race another write. The fixtures below are a hostile
//! modal select, a race harness and a queued atomic run that outlasts its timeout.

use app::admin::actions::{
    ChangeAuthor, ChangeAuthorInput, CopyCategoryInput, CopyCategoryToSelected, Feature, Publish, PublishInput,
    SchedulePost, SchedulePostInput, open_original,
};
use app::admin::resources::{CommentResource, PostResource, StaffResource};
use app::models::{Category, DatabaseNotification, Post, PostPolicy, Role, Stage, User};
use halogen::action::{Actions, BulkActions, RecordOutcome};
use halogen::events::{ActionRan, FieldChange};
use halogen::form::{Form, Select, TextInput};
use halogen::macro_support::{ResourceCapabilities, RunInput};
use halogen::schema::props::OptionLabel;
use halogen::table::{Table, TextColumn};
use halogen::testing::assert_write_event;
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Input, Notification, Resource, Status};
use laravel::auth::{Access, policy};
use laravel::db;
use laravel::event;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::time::{Timestamp, ToSpan};
use laravel::{notification, queue};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::support::{edit_of, forge, staff};

#[laravel::test]
async fn publishing_a_draft_writes_it_and_dispatches_action_ran(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor, title: "Draft" })
        .recycle(&forge)
        .await?;
    let events = event::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .flash("toasts.0.title", "Published")
        .flash("toasts.0.body", "Draft")
        .flash("toasts.0.status", "success")
        .flash("toasts.0.duration", "persistent")
        .flash("toasts.0.actions.0.label", "View post");
    let published = Post::find_or_fail(post.id).await?;
    assert!(published.published && published.published_at.is_some());
    assert_eq!(published.stage, Stage::Ready);
    assert_write_event::<ActionRan>(&events, |event| {
        event.panel == "/admin"
            && event.resource == "posts"
            && event.key == json!(post.id)
            && event.actor == json!(editor.id)
            && event.action == "publish"
            && event.change("published")
                == Some(&FieldChange {
                    field: "published".into(),
                    label: None,
                    old: json!(false),
                    new: json!(true),
                    ..FieldChange::default()
                })
    });
    Ok(())
}

#[laravel::test]
async fn publishing_a_post_that_its_writer_changed_since_writes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory().stage(Stage::Ready) { user: &author, title: "Reviewed" })
        .recycle(&forge)
        .await?;
    let events = event::fake();

    // The editor reviews the post in the list, whose row carries the version that Publish sends.
    let list = app
        .halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let reviewed = list
        .prop(&format!("recordActions.{}.publish.version", post.id))
        .cloned()
        .expect("the row's Publish carries the post's version");
    assert_eq!(reviewed, json!(0), "the version is the save counter");

    // The writer saves a change after the editor opened the post.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post).set(Post::title, "Rewritten").version(reviewed.clone()),
        )
        .acting_as_past_challenge(&author)
        .from(&app.halogen().tenant(&forge).edit_url::<PostResource>(post.id))
        .await
        .assert_redirect();

    let publish = |version: Value| {
        app.halogen()
            .tenant(&forge)
            .versions([(post.id, version)])
            .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
            .acting_as_past_challenge(&editor)
            .from("/admin/forge/posts")
            .follow_redirects()
    };
    publish(reviewed)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_action_halted()
        .assert_notified(Status::Danger, "The post has changed. Reload and try again.");
    assert!(
        !Post::find_or_fail(post.id).await?.published,
        "the stale publish writes nothing"
    );
    assert!(events.dispatched::<ActionRan>().is_empty());

    // Once the editor reads the rewrite, the post publishes.
    publish(json!(1))
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Published");
    assert!(Post::find_or_fail(post.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn the_modal_input_is_validated_and_typed(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let url = format!("/admin/forge/posts/{}/actions/publish", post.id);

    // Neither a phrase nor a day before the magazine was founded is a time to publish at.
    for published_at in ["next week", "2018-12-31T10:00:00Z"] {
        app.post(&url)
            .json(json!({ "published_at": published_at }))
            .acting_as_past_challenge(&editor)
            .await
            .assert_unprocessable()
            .assert_invalid(&["published_at"]);
    }
    assert!(!Post::find_or_fail(post.id).await?.published);

    let at: Timestamp = "2026-12-02T10:30:00Z".parse().unwrap();
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: Some(at) })
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.published_at, Some(at));
    Ok(())
}

#[laravel::test]
async fn a_record_that_does_not_offer_the_action_forbids_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let contributor = staff(Role::Contributor).await?;
    let pitched = create!(Post::factory() { user: &contributor }).recycle(&forge).await?;
    let published = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;
    let events = event::fake();

    // An editor publishes a contributor's post, and the action hides itself on a published one.
    for (user, key) in [(&contributor, pitched.id), (&editor, published.id)] {
        app.halogen()
            .tenant(&forge)
            .call_action::<PostResource, Publish>(key, PublishInput { published_at: None })
            .acting_as_past_challenge(user)
            .await
            .assert_forbidden();
    }
    assert!(!Post::find_or_fail(pitched.id).await?.published);
    events.assert_not_dispatched::<ActionRan>();
    Ok(())
}

#[laravel::test]
async fn an_unknown_action_or_a_record_outside_the_scope_is_missing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let editor = staff(Role::Editor).await?;
    let mine = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    let theirs = create!(Post::factory() { user: &editor }).recycle(&forge).await?;

    app.post(format!("/admin/forge/posts/{}/actions/unpublish", mine.id))
        .json(json!({}))
        .acting_as_past_challenge(&author)
        .await
        .assert_not_found();
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(theirs.id, PublishInput { published_at: None })
        .acting_as_past_challenge(&author)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn each_row_carries_the_states_of_its_actions(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let contributor = staff(Role::Contributor).await?;
    let syndicated = create!(Post::factory() { user: &author, canonical_url: "https://example.com/hello" })
        .recycle(&forge)
        .await?;
    let pitched = create!(Post::factory() { user: &contributor }).recycle(&forge).await?;

    // An editor publishes and hands over any post; the original opens only where there is one.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .assert_record_action_enabled::<Publish>(syndicated.id)
        .assert_record_action_visible::<ChangeAuthor>(syndicated.id)
        .assert_record_action_has_url(&open_original(), syndicated.id, "https://example.com/hello")
        .assert_record_action_visible::<Publish>(pitched.id)
        .assert_record_action_visible::<ChangeAuthor>(pitched.id)
        .missing(&format!("recordActions.{}.open-original", pitched.id));

    // An author publishes their own post and hands it to nobody; a contributor waits for an editor.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .assert_record_action_visible::<Publish>(syndicated.id)
        .assert_record_action_hidden::<ChangeAuthor>(syndicated.id);
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&contributor)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<Publish>(pitched.id)
        .assert_record_action_hidden::<ChangeAuthor>(pitched.id);
    Ok(())
}

#[laravel::test]
async fn one_action_features_a_post_or_unfeatures_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory().published() { user: &editor, title: "Rust 2027" })
        .recycle(&forge)
        .await?;
    let pinned = create!(Post::factory().published() { user: &editor, featured: true })
        .recycle(&forge)
        .await?;
    let draft = create!(Post::factory() { user: &editor }).recycle(&forge).await?;

    // The trigger reads, draws and colors itself by the post, and a draft has nothing to feature.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .assert_action_has_label::<Feature>("Feature")
        .equals(
            &format!("recordActions.{}.feature", post.id),
            json!({ "label": "Feature", "icon": "pin", "color": "primary" }),
        )
        .equals(
            &format!("recordActions.{}.feature", pinned.id),
            json!({ "label": "Unfeature", "icon": "pin-off", "color": "gray" }),
        )
        .assert_record_action_hidden::<Feature>(draft.id);

    for (post, featured, toast) in [
        (&post, true, "Featured on the home page"),
        (&pinned, false, "Taken off the home page"),
    ] {
        app.halogen()
            .tenant(&forge)
            .call_action::<PostResource, Feature>(post.id, ())
            .acting_as_past_challenge(&editor)
            .from("/admin/forge/posts")
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, toast);
        assert_eq!(Post::find_or_fail(post.id).await?.featured, featured);
    }
    Ok(())
}

#[laravel::test]
async fn a_writer_learns_who_features_posts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let post = create!(Post::factory().published() { user: &author })
        .recycle(&forge)
        .await?;

    // The policy's `false` has no words of its own, so the action's fallback tells the writer.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .equals(
            &format!("recordActions.{}.feature.authorizationNotification", post.id),
            "An editor features posts on the home page",
        );
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Feature>(post.id, ())
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    assert!(!Post::find_or_fail(post.id).await?.featured);
    Ok(())
}

#[laravel::test]
async fn changing_the_author_writes_it_and_dispatches_action_ran(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let events = event::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, ChangeAuthor>(post.id, ChangeAuthorInput { user_id: author.id })
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notified(Status::Success, "Author changed");
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, author.id);
    assert_write_event::<ActionRan>(&events, |event| {
        event.action == "change-author"
            && event.change("user_id")
                == Some(&FieldChange {
                    field: "user_id".into(),
                    label: None,
                    old: json!(editor.id),
                    new: json!(author.id),
                    ..FieldChange::default()
                })
    });
    Ok(())
}

#[laravel::test]
async fn handing_a_post_to_the_writer_who_has_it_halts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = create!(User::factory().has(User::publications, &forge).author() { name: "An Pham" }).await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    let events = event::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, ChangeAuthor>(post.id, ChangeAuthorInput { user_id: author.id })
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_action_halted()
        .assert_notified(Status::Danger, "An Pham already writes this post");
    events.assert_not_dispatched::<ActionRan>();
    Ok(())
}

#[laravel::test]
async fn the_select_sends_the_users_key_as_text(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;

    app.post(format!("/admin/forge/posts/{}/actions/change-author", post.id))
        .json(json!({ "user_id": author.id.to_string() }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, author.id);
    Ok(())
}

#[laravel::test]
async fn the_new_author_is_one_the_modals_select_offers(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let url = format!("/admin/forge/posts/{}/actions/change-author", post.id);
    let events = event::fake();

    app.post(&url)
        .json(json!({ "user_id": i64::MAX }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("user_id", "The selected new author is invalid.")]);
    app.post(&url)
        .json(json!({}))
        .acting_as_past_challenge(&editor)
        .await
        .assert_unprocessable()
        .assert_invalid(&["user_id"]);
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, editor.id);
    events.assert_not_dispatched::<ActionRan>();
    Ok(())
}

#[laravel::test]
async fn only_an_editor_hands_a_post_over(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let editor = staff(Role::Editor).await?;
    let mine = create!(Post::factory() { user: &author }).recycle(&forge).await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, ChangeAuthor>(mine.id, ChangeAuthorInput { user_id: editor.id })
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    assert_eq!(Post::find_or_fail(mine.id).await?.user_id, author.id);
    Ok(())
}

#[laravel::test]
async fn change_author_opens_on_the_posts_current_author(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = create!(User::factory().has(User::publications, &forge).author() { name: "An Pham" }).await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;

    let modal = app
        .halogen()
        .tenant(&forge)
        .action_modal::<PostResource, ChangeAuthor>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_action_modal();
    assert_eq!(modal.fill.unwrap()["user_id"], json!(author.id));
    assert_eq!(
        modal.option_labels.0["user_id"],
        OptionLabel::Label("An Pham".to_owned())
    );

    // The modal is the run's: a writer who may not hand the post over gets the run's refusal.
    let mine = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    app.halogen()
        .tenant(&forge)
        .action_modal::<PostResource, ChangeAuthor>(mine.id)
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    // A URL action opens no modal: the typed helper takes none, so the modal's read is written out.
    app.get(format!(
        "/admin/forge/posts/{}/action-modal?action=open-original",
        post.id
    ))
    .acting_as_past_challenge(&editor)
    .await
    .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_precognition_request_validates_the_input_and_runs_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let events = event::fake();
    // A missing author isn't a `ChangeAuthorInput`, so the run's body is written out.
    let precognition = |input: Value| {
        app.post(format!("/admin/forge/posts/{}/actions/change-author", post.id))
            .json(input)
            .acting_as_past_challenge(&editor)
            .precognitive_only([ChangeAuthorInput::user_id])
    };

    precognition(json!({ "user_id": author.id }))
        .await
        .assert_successful_precognition();
    precognition(json!({}))
        .await
        .assert_precognition_invalid([ChangeAuthorInput::user_id]);
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, editor.id);
    events.assert_not_dispatched::<ActionRan>();
    Ok(())
}

#[laravel::test]
async fn schedule_instead_opens_on_publishs_time_and_plans_the_post(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor, title: "Draft" })
        .recycle(&forge)
        .await?;
    let next_year = Timestamp::now() + (24 * 365).hours();

    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals(
            "resource.table.recordActions.0.extraFooterActions.0.name",
            "schedule-post",
        )
        .equals(
            "resource.table.recordActions.0.extraFooterActions.0.label",
            "Schedule instead",
        );

    // Publish's modal offers "Schedule instead" to whom its policy lets schedule the post.
    let publish = app
        .halogen()
        .tenant(&forge)
        .action_modal::<PostResource, Publish>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_action_modal();
    let offered: Vec<_> = publish.footer_actions.unwrap().into_keys().collect();
    assert_eq!(offered, ["schedule-post"]);

    // "Schedule instead" starts from Publish's input once it is valid.
    let footer_modal = |parent: Value| {
        app.halogen()
            .tenant(&forge)
            .footer_action_modal::<PostResource, Publish, SchedulePost>(post.id, parent)
            .acting_as_past_challenge(&editor)
    };
    let opened = footer_modal(json!({ "published_at": next_year }))
        .await
        .assert_action_modal();
    assert!(opened.fill.unwrap()["publish_on"].is_string());
    // An invalid one answers with its fields' errors, which Publish's modal shows as the footer's closes.
    footer_modal(json!({ "published_at": "someday" }))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("published_at", "The publish at field must be a valid date.")]);

    let schedule = |publish_on: Timestamp| {
        app.halogen()
            .tenant(&forge)
            .call_footer_action::<PostResource, Publish, SchedulePost>(
                post.id,
                SchedulePostInput {
                    publish_on: Some(publish_on),
                },
            )
            .acting_as_past_challenge(&editor)
    };
    schedule(Timestamp::now())
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("publish_on", "The publish on field must be a date after now.")]);
    schedule(next_year)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Scheduled");
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.stage, Stage::Ready);
    assert!(!post.published, "a scheduled post waits in the calendar");
    assert_eq!(post.published_at.map(|at| at.as_second()), Some(next_year.as_second()));
    Ok(())
}

#[laravel::test]
async fn only_staff_who_moderate_comments_see_add_comment(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    let add_comment = format!(
        "http://localhost/admin/forge/comments/create?fill%5Bpost_id%5D={}",
        post.id
    );

    for role in [Role::Moderator, Role::Editor] {
        app.halogen()
            .tenant(&forge)
            .show::<PostResource>(post.id)
            .acting_as_past_challenge(&staff(role).await?)
            .await
            .assert_halogen()
            .equals("actionStates.add-comment.url", add_comment.clone());
    }
    // The post's author and a viewer read the post, but the comment form would refuse them.
    for reader in [author, staff(Role::Viewer).await?] {
        app.halogen()
            .tenant(&forge)
            .show::<PostResource>(post.id)
            .acting_as_past_challenge(&reader)
            .await
            .assert_halogen()
            .missing("actionStates.add-comment");
        app.halogen()
            .tenant(&forge)
            .create::<CommentResource>()
            .acting_as_past_challenge(&reader)
            .await
            .assert_forbidden();
    }
    Ok(())
}

/// The request as the panel's page sends it: an Inertia visit from the list.
fn visit(request: TestRequest, user: &User, version: &str) -> TestRequest {
    request
        .acting_as_past_challenge(user)
        .from("/admin/forge/posts")
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .header("accept", "text/html, application/xhtml+xml")
}

#[track_caller]
fn assert_throttled(response: &TestResponse) {
    response
        .assert_status(429)
        .assert_header_present("retry-after")
        .assert_error::<TooManyAttempts>();
    let page = response.assert_halogen();
    page.assert_action_halted();
    let toast = &page.page().flash["toasts"][0];
    assert_eq!(toast["title"], "Too many attempts");
    assert!(
        toast["body"]
            .as_str()
            .is_some_and(|body| body.starts_with("Try again in ")),
        "{toast}"
    );
}

#[laravel::test]
async fn a_record_action_over_its_rate_limit_is_a_429_with_a_toast(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let other = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let version = app.halogen::<User>().asset_version().await;
    let change_author = |post: &Post, to: &User| {
        let input = ChangeAuthorInput { user_id: to.id };
        visit(
            app.halogen()
                .tenant(&forge)
                .call_action::<PostResource, ChangeAuthor>(post.id, input),
            &editor,
            &version,
        )
    };

    for to in [&author, &editor, &author, &editor, &author] {
        change_author(&post, to).await.assert_redirect();
    }
    assert_throttled(&change_author(&post, &editor).await);
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, author.id);

    // The limit counts each post on its own, and gives the runs back over the minute.
    change_author(&other, &author).await.assert_redirect();
    app.travel(1.minutes());
    change_author(&post, &editor).await.assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, editor.id);
    Ok(())
}

/// No user has this key, so the staff's scope offers it to nobody.
const NOBODY: i64 = i64::MAX;

/// Hands a post over to the user that its modal's select defaults to.
#[derive(halogen::Action)]
pub struct HandOverByDefault;

/// Hands a post over to the user that its modal's select turns any choice into.
#[derive(halogen::Action)]
pub struct HandOverTransformed;

#[derive(Input, Serialize, Deserialize)]
pub struct HandOverInput {
    pub user_id: i64,
}

#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "handed-posts")]
impl halogen::ResourceHooks for HandedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((Select::relationship(Post::user_id, User::name).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<HandOverByDefault>().add::<HandOverTransformed>()
    }
}

async fn hand_over(post: &mut Post, input: HandOverInput) -> laravel::Result<ActionResult> {
    post.update().user_id(input.user_id).await?;
    Ok(ActionResult::none())
}

impl Action for HandOverByDefault {
    type Model = Post;
    type User = User;
    type Input = HandOverInput;

    fn definition(definition: ActionDefinition<Post, HandOverInput>) -> ActionDefinition<Post, HandOverInput> {
        definition.schema((Select::relationship(HandOverInput::user_id, User::name).default(NOBODY),))
    }

    async fn authorize(_user: &User, _post: &Post) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(post: &mut Post, _user: &User, input: HandOverInput) -> laravel::Result<ActionResult> {
        hand_over(post, input).await
    }
}

impl Action for HandOverTransformed {
    type Model = Post;
    type User = User;
    type Input = HandOverInput;

    fn definition(definition: ActionDefinition<Post, HandOverInput>) -> ActionDefinition<Post, HandOverInput> {
        definition
            .schema((Select::relationship(HandOverInput::user_id, User::name).dehydrate_state_with(|_| json!(NOBODY)),))
    }

    async fn authorize(_user: &User, _post: &Post) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(post: &mut Post, _user: &User, input: HandOverInput) -> laravel::Result<ActionResult> {
        hand_over(post, input).await
    }
}

/// Runs `action` of `HandedPostResource` on `post` as `user`, with the staff's resource as the author
/// select's.
async fn run_handover(user: &User, post: &Post, action: &str, input: Value) -> laravel::Result<ActionResult> {
    let Value::Object(input) = input else {
        unreachable!("the input is an object")
    };
    let staff = StaffResource::new();
    let related: [(&str, &dyn Resource<User>); 1] = [("user_id", &staff)];
    HandedPostResource::new()
        .actions()
        .run_action(user, &post.id.to_string(), action, RunInput::new(input), None, &related)
        .await
}

#[laravel::test]
async fn a_modal_select_checks_the_value_its_default_and_dehydration_give(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;

    // The default stands in for the choice that the input leaves out, and `dehydrate_state` for the
    // one it sends: neither is a user that the form's author select offers.
    for (action, input) in [
        ("hand-over-by-default", json!({})),
        ("hand-over-transformed", json!({ "user_id": author.id.to_string() })),
    ] {
        let error = run_handover(&editor, &post, action, input)
            .await
            .expect_err("the run fails");
        assert_eq!(error.status().as_u16(), 422, "{action}");
    }
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, editor.id);

    run_handover(
        &editor,
        &post,
        "hand-over-by-default",
        json!({ "user_id": author.id.to_string() }),
    )
    .await?;
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, author.id);
    Ok(())
}

// A test runs on one connection, so the race harness below stands in for the other writer: each
// check hands the post over to the other user before it decides on the post as the run read it. A
// run reads its record again, locked, inside its transaction, and checks it again there, so the
// post stays with its new author.

#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "contested-posts")]
impl halogen::ResourceHooks for ContestedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<PublishContested>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<PublishContestedSelected>()
    }
}

/// Hands `post` over to the other user when `user` still has it, as a concurrent "Change author"
/// would, then decides whether `user` may publish the post as the run read it.
async fn hand_over_and_authorize(user: &User, post: &Post) -> laravel::Result<Access> {
    let (user_id, post_id) = (user.id, post.id);
    db::query!(
        "UPDATE posts SET user_id = (SELECT id FROM users WHERE id <> {user_id} ORDER BY id LIMIT 1)
         WHERE id = {post_id} AND user_id = {user_id}"
    )
    .update()
    .await?;
    Ok(PostPolicy::publish(user, post))
}

#[derive(halogen::Action)]
pub struct PublishContested;

impl Action for PublishContested {
    type Model = Post;
    type User = User;
    type Input = ();

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        hand_over_and_authorize(user, post).await
    }

    async fn handle(post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        post.update().published(true).await?;
        Ok(ActionResult::none())
    }
}

#[derive(halogen::Action)]
pub struct PublishContestedSelected;

impl BulkAction for PublishContestedSelected {
    type Model = Post;
    type User = User;
    type Input = ();

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        hand_over_and_authorize(user, post).await
    }

    async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
        post.update().published(true).await
    }
}

/// Decides on a post as `PostPolicy` does, once it has handed the post over as [`hand_over_and_authorize`] does.
pub struct HandingOverPolicy;

#[policy]
impl HandingOverPolicy {
    pub fn view_any(user: &User) -> bool {
        PostPolicy::view_any(user)
    }

    pub fn create(user: &User) -> Access {
        PostPolicy::create(user)
    }

    pub async fn update(user: &User, post: &Post) -> laravel::Result<Access> {
        let (user_id, post_id) = (user.id, post.id);
        db::query!(
            "UPDATE posts SET user_id = (SELECT id FROM users WHERE id <> {user_id} ORDER BY id LIMIT 1)
             WHERE id = {post_id} AND user_id = {user_id}"
        )
        .update()
        .await?;
        Ok(PostPolicy::update(user, post))
    }

    pub fn delete(user: &User, post: &Post) -> Access {
        PostPolicy::delete(user, post)
    }
}

#[halogen::resource(model = Post, policy = HandingOverPolicy, without_tenant_scope, user = User, slug = "handed-posts")]
impl halogen::ResourceHooks for HandedOverPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

fn with_handed_over_posts() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<HandedOverPostResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_handed_over_posts)]
async fn a_save_without_a_version_is_authorized_again_once_it_holds_the_post(app: Application) -> laravel::Result<()> {
    let (author, editor, post) = contested().await?;

    app.halogen()
        .tenant(&forge().await?)
        .update::<HandedOverPostResource>(post.id, FormData::new().set(Post::title, "Changed"))
        .acting_as_past_challenge(&author)
        .from("/admin/forge/handed-posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can only edit your own posts");
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.user_id, editor.id);
    assert_ne!(post.title, "Changed");
    Ok(())
}

/// An author who publishes their own post, and the editor whom a concurrent write hands it to.
async fn contested() -> laravel::Result<(User, User, Post)> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    Ok((author, editor, post))
}

#[laravel::test]
async fn a_record_action_checks_the_record_again_once_it_holds_its_lock(_app: Application) -> laravel::Result<()> {
    let (author, editor, post) = contested().await?;

    let ran = ContestedPostResource::new()
        .actions()
        .run_action(
            &author,
            &post.id.to_string(),
            "publish-contested",
            RunInput::default(),
            None,
            &[],
        )
        .await;
    assert_eq!(ran.err().map(|error| error.status().as_u16()), Some(403));
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!((post.user_id, post.published), (editor.id, false));
    Ok(())
}

#[laravel::test]
async fn a_bulk_action_skips_a_record_that_no_longer_allows_it_once_locked(_app: Application) -> laravel::Result<()> {
    let (author, editor, post) = contested().await?;

    let outcome = ContestedPostResource::new()
        .actions()
        .run_bulk_action(
            &author,
            "publish-contested-selected",
            &[post.id.to_string()],
            Default::default(),
            RunInput::default(),
        )
        .await?;
    assert_eq!(outcome.records().len(), 1);
    assert_eq!(
        outcome.outcome(&post.id.to_string()),
        Some(&RecordOutcome::Rejected(None))
    );
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!((post.user_id, post.published), (editor.id, false));
    Ok(())
}

#[laravel::test]
async fn copy_category_to_selected_writes_only_the_selected_posts_within_the_users_scope(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let other = staff(Role::Author).await?;
    let rust = Category::create()
        .publication_id(forge.id)
        .name("Rust")
        .slug("rust")
        .await?;
    let source = create!(Post::factory() { user: &author, title: "Series", category_id: rust.id })
        .recycle(&forge)
        .await?;
    let mine = create!(Post::factory() { user: &author, title: "Part two" })
        .recycle(&forge)
        .await?;
    let unselected = create!(Post::factory() { user: &author, title: "Elsewhere" })
        .recycle(&forge)
        .await?;
    let theirs = create!(Post::factory() { user: &other, title: "Not mine" })
        .recycle(&forge)
        .await?;

    // The list offers it with the field that the selection fills, and selection without a bulk action.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .equals("resource.table.selectable", true)
        .equals(
            "resource.table.recordActions.2.group.0.group.2.name",
            "copy-category-to-selected",
        )
        .equals(
            "resource.table.recordActions.2.group.0.group.2.selectedRecordsField",
            "posts",
        );

    // Another writer's post is outside the author's scope, so its forged key reaches nothing.
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, CopyCategoryToSelected>(
            source.id,
            CopyCategoryInput {
                posts: vec![mine.id, theirs.id],
            },
        )
        .acting_as_past_challenge(&author)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Copied the category to 1 posts");
    assert_eq!(Post::find_or_fail(mine.id).await?.category_id, Some(rust.id));
    assert_eq!(Post::find_or_fail(unselected.id).await?.category_id, None);
    assert_eq!(Post::find_or_fail(theirs.id).await?.category_id, None);

    // A selection beyond the table's cap is refused whole.
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, CopyCategoryToSelected>(
            source.id,
            CopyCategoryInput {
                posts: vec![mine.id; 1001],
            },
        )
        .acting_as_past_challenge(&author)
        .await
        .assert_status(422);
    Ok(())
}

// A queued atomic run that outlasts its job's timeout writes nothing: the job stops while the first post waits,
// its transaction rolls back, and every post fails as out of time.

#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "unhurried-posts")]
impl halogen::ResourceHooks for UnhurriedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
            .add::<PublishUnhurried>()
            .add::<PublishEach>()
            .add::<PublishChecked>()
    }
}

#[derive(halogen::Action)]
pub struct PublishUnhurried;

impl BulkAction for PublishUnhurried {
    type Model = Post;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition.label("Publish").atomic().queued().timeout(1.seconds())
    }

    async fn authorize(_user: &User, _post: &Post) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
        post.update().published(true).await?;
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        Ok(())
    }
}

// A queued run writes each of these posts alone, and waits at the second one that it takes past its timeout. The
// database gives the records in an order of its own.
#[derive(halogen::Action)]
pub struct PublishEach;

impl BulkAction for PublishEach {
    type Model = Post;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition.label("Publish each").queued().timeout(4.seconds())
    }

    async fn authorize(_user: &User, _post: &Post) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
        let is_second = Post::query()
            .filter(Post::title.is_in(["First", "Second", "Third"]))
            .filter(Post::published.eq(true))
            .count()
            .await?
            > 0;
        if is_second {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        }
        post.update().published(true).await?;
        Ok(())
    }
}

// The policy of the post titled "Broken" can't answer.
#[derive(halogen::Action)]
pub struct PublishChecked;

impl BulkAction for PublishChecked {
    type Model = Post;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition.label("Publish checked")
    }

    async fn authorize(_user: &User, post: &Post) -> laravel::Result<Access> {
        if post.title == "Broken" {
            return Err(laravel::Error::msg("the policy's service is down"));
        }
        Ok(Access::allow())
    }

    async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
        post.update().published(true).await?;
        Ok(())
    }
}

// The queue's jobs find their resource in the panels that the application booted with, so the fixture is one of them.
fn with_unhurried_posts() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<UnhurriedPostResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_unhurried_posts)]
async fn a_queued_atomic_run_past_its_timeout_publishes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mut posts = Vec::new();
    for title in ["Ports", "Lifetimes"] {
        posts.push(
            create!(Post::factory() { user: &editor, title: title, published: false })
                .recycle(&forge)
                .await?,
        );
    }
    let queue = queue::fake();
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<UnhurriedPostResource, PublishUnhurried>(posts.iter().map(|post| post.id), ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    queue.assert_bulk_batch(1);
    let (jobs, finished) = queue.queued_run::<UnhurriedPostResource, DatabaseNotification, _>();
    for job in jobs {
        let ran = app.job(job).await;
        let error = ran.error().map(|error| format!("{error:#}"));
        assert!(
            error
                .as_deref()
                .is_some_and(|error| error.contains("ran longer than its timeout")),
            "the job ended with {error:?}"
        );
    }
    app.callback(finished).failed_jobs(1).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();

    for post in &posts {
        assert!(
            !Post::find_or_fail(post.id).await?.published,
            "{} stays a draft",
            post.title
        );
    }
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        notification.title == "Publish: done for 0, skipped 2"
            && notification.body.as_deref() == Some("2 failed: out of time.")
            && notification.status == Status::Danger
    });
    Ok(())
}

/// A post of The Forge's for each of `titles`, in their order.
async fn drafts(editor: &User, titles: [&str; 3]) -> laravel::Result<Vec<Post>> {
    let forge = forge().await?;
    let mut posts = Vec::new();
    for title in titles {
        posts.push(
            create!(Post::factory() { user: editor, title: title, published: false })
                .recycle(&forge)
                .await?,
        );
    }
    Ok(posts)
}

async fn published(posts: &[Post]) -> laravel::Result<usize> {
    let mut published = 0;
    for post in posts {
        published += usize::from(Post::find_or_fail(post.id).await?.published);
    }
    Ok(published)
}

#[laravel::test(app = with_unhurried_posts)]
async fn a_queued_run_past_its_timeout_reports_the_records_that_it_wrote(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let posts = drafts(&editor, ["First", "Second", "Third"]).await?;
    let queue = queue::fake();
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge().await?)
        .call_bulk_action::<UnhurriedPostResource, PublishEach>(posts.iter().map(|post| post.id), ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let (jobs, finished) = queue.queued_run::<UnhurriedPostResource, DatabaseNotification, _>();
    for job in jobs {
        assert!(app.job(job).await.error().is_some());
    }
    app.callback(finished).failed_jobs(1).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();

    assert_eq!(published(&posts).await?, 1);
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        notification.title == "Publish each: done for 1, skipped 2"
            && notification
                .body
                .as_deref()
                .is_some_and(|body| body.contains("1 failed: out of time.") && body.contains("1 not attempted"))
    });
    Ok(())
}

#[laravel::test(app = with_unhurried_posts)]
async fn a_queued_run_whose_worker_died_reports_the_records_that_it_wrote(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let posts = drafts(&editor, ["First", "Second", "Third"]).await?;
    let queue = queue::fake();
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge().await?)
        .call_bulk_action::<UnhurriedPostResource, PublishEach>(posts.iter().map(|post| post.id), ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let (jobs, finished) = queue.queued_run::<UnhurriedPostResource, DatabaseNotification, _>();
    for job in jobs {
        let killed = std::time::Duration::from_secs(3);
        assert!(tokio::time::timeout(killed, app.job(job)).await.is_err());
    }
    app.callback(finished).failed_jobs(1).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();

    assert_eq!(published(&posts).await?, 1);
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        notification.title == "Publish each: done for 1, skipped 2"
            && notification
                .body
                .as_deref()
                .is_some_and(|body| body.contains("1 failed: out of time.") && body.contains("1 not attempted"))
    });
    Ok(())
}

#[laravel::test(app = with_unhurried_posts)]
async fn a_bulk_run_keeps_what_it_wrote_when_a_later_records_policy_fails(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let posts = drafts(&editor, ["First", "Broken", "Last"]).await?;
    let ran = app
        .halogen()
        .tenant(&forge().await?)
        .call_bulk_action::<UnhurriedPostResource, PublishChecked>(posts.iter().map(|post| post.id), ())
        .acting_as_past_challenge(&editor)
        // The posts' own list can't show the one whose policy fails.
        .from("/admin/forge/posts")
        .follow_redirects()
        .await;
    ran.assert_halogen()
        .flash("toasts.0.title", "Publish checked: done for 2, skipped 1");
    for (post, is_published) in posts.iter().zip([true, false, true]) {
        assert_eq!(
            Post::find_or_fail(post.id).await?.published,
            is_published,
            "{}",
            post.title
        );
    }
    Ok(())
}
