//! The posts' record actions: `Publish` with its modal and its "Schedule instead", the row menu of
//! "Feature" and "Change author" in its Editorial section, "Open original", and "Add comment", which
//! only staff who moderate comments see, the modals that open on the record, Precognition on their
//! endpoint, their rate limits, and runs that race another write. The fixtures below are a hostile
//! modal select and a race harness.

use app::admin::actions::{
    ChangeAuthor, ChangeAuthorInput, CopyCategoryInput, CopyCategoryToSelected, Feature, Publish, PublishInput,
    PublishSelected, SchedulePost, SchedulePostInput, open_original,
};
use app::admin::resources::{CommentResource, PostResource, StaffResource};
use app::models::{Category, Post, PostPolicy, Role, Stage, User};
use halogen::action::{Actions, BulkActions, RecordOutcome};
use halogen::events::{ActionRan, FieldChange};
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Color, Input, Resource, ResourceActions, Status};
use laravel::auth::Access;
use laravel::db;
use laravel::event;
use laravel::model::create;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::edit_of;
use crate::support::{ActingAsStaff, forge, staff};

#[laravel::test]
async fn the_list_offers_the_record_actions(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.0.name", "publish")
        .equals("resource.table.recordActions.0.label", "Publish")
        .equals("resource.table.recordActions.0.icon", "send")
        .assert_action_has_color::<Publish>(Color::Success)
        .equals("resource.table.recordActions.0.requiresConfirmation", true)
        .equals("resource.table.recordActions.0.schema.0.name", "published_at")
        .equals("resource.table.recordActions.0.schema.0.label", "Publish at")
        .equals("resource.table.recordActions.0.schema.0.minDate", "2019-04-01")
        .equals("resource.table.recordActions.0.keyBindings", "alt+shift+p");
    Ok(())
}

#[laravel::test]
async fn publishing_a_draft_writes_it_and_dispatches_action_ran(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &editor, title: "Draft" })
        .recycle(&forge)
        .await?;
    let events = event::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .flash("toasts.0.title", "Published.")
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
                    old: json!(false),
                    new: json!(true),
                })
    });
    Ok(())
}

#[laravel::test]
async fn publishing_a_post_that_its_writer_changed_since_writes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory().stage(Stage::Ready) { user: &author, title: "Reviewed" })
        .recycle(&forge)
        .await?;
    let events = event::fake();

    // The editor reviews the post in the list, whose row carries the version that Publish sends.
    let list = app
        .halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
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
        .acting_as_staff(&author)
        .from(&app.halogen().tenant(&forge).edit_url::<PostResource>(post.id))
        .await
        .assert_redirect();

    let publish = |version: Value| {
        app.halogen()
            .tenant(&forge)
            .versions([(post.id, version)])
            .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
            .acting_as_staff(&editor)
            .from("/admin/forge/posts")
            .follow_redirects()
    };
    publish(reviewed)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_action_halted()
        .assert_notified(Status::Danger, "The post changed since you opened it.");
    assert!(
        !Post::find_or_fail(post.id).await?.published,
        "the stale publish writes nothing"
    );
    assert!(events.dispatched::<ActionRan>().is_empty());

    // Once the editor reads the rewrite, the post publishes.
    publish(json!(1))
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Published.");
    assert!(Post::find_or_fail(post.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn the_modal_input_is_validated_and_typed(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let url = format!("/admin/forge/posts/{}/actions/publish", post.id);

    // Neither a phrase nor a day before the magazine was founded is a time to publish at.
    for published_at in ["next week", "2018-12-31T10:00:00Z"] {
        app.post(&url)
            .json(json!({ "published_at": published_at }))
            .acting_as_staff(&editor)
            .await
            .assert_unprocessable()
            .assert_invalid(&["published_at"]);
    }
    assert!(!Post::find_or_fail(post.id).await?.published);

    let at: Timestamp = "2026-12-02T10:30:00Z".parse().unwrap();
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: Some(at) })
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.published_at, Some(at));
    Ok(())
}

#[laravel::test]
async fn a_record_that_does_not_offer_the_action_forbids_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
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
            .acting_as_staff(user)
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
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let mine = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    let theirs = create!(Post::factory() { user: &editor }).recycle(&forge).await?;

    app.post(format!("/admin/forge/posts/{}/actions/unpublish", mine.id))
        .json(json!({}))
        .acting_as_staff(&author)
        .await
        .assert_not_found();
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(theirs.id, PublishInput { published_at: None })
        .acting_as_staff(&author)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_row_menu_groups_the_editorial_actions_and_open_original(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let editorial = "resource.table.recordActions.2.group.0";
    let change_author = "resource.table.recordActions.2.group.0.group.1";
    let open_original = "resource.table.recordActions.2.group.1";
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.0.name", "publish")
        .equals(&format!("{editorial}.label"), "Editorial")
        .equals(&format!("{editorial}.group.0.name"), "feature")
        .equals(&format!("{change_author}.name"), "change-author")
        .assert_action_has_label::<ChangeAuthor>("Change author")
        .equals(&format!("{change_author}.modalHeading"), "Hand the post over")
        .equals(
            &format!("{change_author}.modalDescription"),
            "The new author can edit, publish and delete it.",
        )
        .equals(&format!("{change_author}.modalSubmitActionLabel"), "Change author")
        .equals(&format!("{change_author}.modalIcon"), "user-pen")
        .equals(&format!("{change_author}.modalWidth"), "md")
        .equals(&format!("{change_author}.schema.0.name"), "user_id")
        .equals(&format!("{change_author}.schema.0.label"), "New author")
        .equals(&format!("{change_author}.schema.0.relationship.titleAttribute"), "name")
        .equals(&format!("{open_original}.name"), "open-original")
        .equals(&format!("{open_original}.icon"), "external-link")
        .equals(&format!("{open_original}.shouldOpenUrlInNewTab"), true)
        .missing(&format!("{open_original}.url"));
    Ok(())
}

#[laravel::test]
async fn each_row_carries_the_states_of_its_actions(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let syndicated = create!(Post::factory() { user: &author, canonical_url: "https://example.com/hello" })
        .recycle(&forge)
        .await?;
    let pitched = create!(Post::factory() { user: &contributor }).recycle(&forge).await?;

    // An editor publishes and hands over any post; the original opens only where there is one.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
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
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .assert_record_action_visible::<Publish>(syndicated.id)
        .assert_record_action_hidden::<ChangeAuthor>(syndicated.id);
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&contributor)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<Publish>(pitched.id)
        .assert_record_action_hidden::<ChangeAuthor>(pitched.id);
    Ok(())
}

#[laravel::test]
async fn one_action_features_a_post_or_unfeatures_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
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
        .acting_as_staff(&editor)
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
        (&post, true, "Featured on the home page."),
        (&pinned, false, "Taken off the home page."),
    ] {
        app.halogen()
            .tenant(&forge)
            .call_action::<PostResource, Feature>(post.id, ())
            .acting_as_staff(&editor)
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
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let post = create!(Post::factory().published() { user: &author })
        .recycle(&forge)
        .await?;

    // The policy's `false` has no words of its own, so the action's fallback tells the writer.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .equals(
            &format!("recordActions.{}.feature.authorizationNotification", post.id),
            "An editor features posts on the home page.",
        );
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Feature>(post.id, ())
        .acting_as_staff(&author)
        .await
        .assert_forbidden();
    assert!(!Post::find_or_fail(post.id).await?.featured);
    Ok(())
}

#[laravel::test]
async fn changing_the_author_writes_it_and_dispatches_action_ran(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let events = event::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, ChangeAuthor>(post.id, ChangeAuthorInput { user_id: author.id })
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notified(Status::Success, "Author changed.");
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, author.id);
    assert_write_event::<ActionRan>(&events, |event| {
        event.action == "change-author"
            && event.change("user_id")
                == Some(&FieldChange {
                    field: "user_id".into(),
                    old: json!(editor.id),
                    new: json!(author.id),
                })
    });
    Ok(())
}

#[laravel::test]
async fn handing_a_post_to_the_writer_who_has_it_halts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = create!(User::factory().has(User::publications, &forge).author() { name: "An Pham" }).await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    let events = event::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, ChangeAuthor>(post.id, ChangeAuthorInput { user_id: author.id })
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_action_halted()
        .assert_notified(Status::Danger, "An Pham already writes this post.");
    events.assert_not_dispatched::<ActionRan>();
    Ok(())
}

#[laravel::test]
async fn the_select_sends_the_users_key_as_text(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;

    app.post(format!("/admin/forge/posts/{}/actions/change-author", post.id))
        .json(json!({ "user_id": author.id.to_string() }))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, author.id);
    Ok(())
}

#[laravel::test]
async fn the_new_author_is_one_the_post_forms_author_select_offers(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let url = format!("/admin/forge/posts/{}/actions/change-author", post.id);
    let events = event::fake();

    app.post(&url)
        .json(json!({ "user_id": i64::MAX }))
        .acting_as_staff(&editor)
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("user_id", "The selected new author is invalid.")]);
    app.post(&url)
        .json(json!({}))
        .acting_as_staff(&editor)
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
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let mine = create!(Post::factory() { user: &author }).recycle(&forge).await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, ChangeAuthor>(mine.id, ChangeAuthorInput { user_id: editor.id })
        .acting_as_staff(&author)
        .await
        .assert_forbidden();
    assert_eq!(Post::find_or_fail(mine.id).await?.user_id, author.id);
    Ok(())
}

#[laravel::test]
async fn change_author_opens_on_the_posts_current_author(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = create!(User::factory().has(User::publications, &forge).author() { name: "An Pham" }).await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    let version = version(&app, &editor).await;

    let page = app
        .halogen()
        .tenant(&forge)
        .action_modal::<PostResource, ChangeAuthor>(post.id, &version)
        .acting_as_staff(&editor)
        .await;
    page.assert_ok();
    let inertia = page.assert_inertia();
    let props = &inertia.page().props;
    assert_eq!(props["actionModal"]["fill"], json!({ "user_id": author.id }));
    assert_eq!(props["actionModal"]["optionLabels"], json!({ "user_id": "An Pham" }));
    assert!(
        props.get("records").is_none(),
        "the partial reload sends the modal alone"
    );

    // The modal is the run's: a writer who may not hand the post over gets the run's refusal.
    let mine = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    app.halogen()
        .tenant(&forge)
        .action_modal::<PostResource, ChangeAuthor>(mine.id, &self::version(&app, &author).await)
        .acting_as_staff(&author)
        .await
        .assert_forbidden();
    // A URL action opens no modal: the typed helper takes none, so the list's reload is written out.
    app.get(format!("/admin/forge/posts?action=open-original&record={}", post.id))
        .acting_as_staff(&editor)
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .header("x-inertia-partial-component", "Halogen/Resources/Index")
        .header("x-inertia-partial-data", "actionModal")
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_precognition_request_validates_the_input_and_runs_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let events = event::fake();
    let precognition = |input: Value| {
        app.post(format!("/admin/forge/posts/{}/actions/change-author", post.id))
            .json(input)
            .acting_as_staff(&editor)
            .header("accept", "application/json")
            .header("precognition", "true")
            .header("precognition-validate-only", "user_id")
    };

    precognition(json!({ "user_id": author.id }))
        .await
        .assert_no_content()
        .assert_header("precognition-success", "true");
    precognition(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["user_id"]);
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, editor.id);
    events.assert_not_dispatched::<ActionRan>();
    Ok(())
}

#[laravel::test]
async fn schedule_instead_opens_on_publishs_time_and_plans_the_post(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &editor, title: "Draft" })
        .recycle(&forge)
        .await?;
    let version = version(&app, &editor).await;
    let next_year = Timestamp::now() + (24 * 365).hours();

    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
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
        .action_modal::<PostResource, Publish>(post.id, &version)
        .acting_as_staff(&editor)
        .await;
    publish.assert_ok();
    assert_eq!(
        publish.assert_inertia().page().props["actionModal"]["footerActions"],
        json!({ "schedule-post": {} })
    );

    // "Schedule instead" starts from Publish's input once it is valid. The renderer asks for JSON, which
    // changes nothing in the page that a valid input gets.
    let footer_modal = |parent: Value| {
        app.halogen()
            .tenant(&forge)
            .footer_action_modal::<PostResource, Publish, SchedulePost>(post.id, parent, &version)
            .acting_as_staff(&editor)
    };
    let opened = footer_modal(json!({ "published_at": next_year })).await;
    opened.assert_ok();
    let inertia = opened.assert_inertia();
    assert!(inertia.page().props["actionModal"]["fill"]["publish_on"].is_string());
    // An invalid one answers with its fields' errors, which Publish's modal shows as the footer's closes.
    footer_modal(json!({ "published_at": "someday" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["published_at"]);

    let schedule = |publish_on: Timestamp| {
        app.halogen()
            .tenant(&forge)
            .call_footer_action::<PostResource, Publish, SchedulePost>(
                post.id,
                SchedulePostInput {
                    publish_on: Some(publish_on),
                },
            )
            .acting_as_staff(&editor)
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
        .assert_notified(Status::Success, "Scheduled.");
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.stage, Stage::Ready);
    assert!(!post.published, "a scheduled post waits in the calendar");
    assert_eq!(post.published_at.map(|at| at.as_second()), Some(next_year.as_second()));
    Ok(())
}

#[laravel::test]
async fn a_url_action_has_no_endpoint(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &editor, canonical_url: "https://example.com/hello" })
        .recycle(&forge)
        .await?;

    app.post(format!("/admin/forge/posts/{}/actions/open-original", post.id))
        .json(json!({}))
        .acting_as_staff(&editor)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn only_staff_who_moderate_comments_see_add_comment(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    let add_comment = format!(
        "http://localhost/admin/forge/comments/create?fill%5Bpost_id%5D={}",
        post.id
    );

    for role in [Role::Moderator, Role::Editor] {
        app.halogen()
            .tenant(&forge)
            .show::<PostResource>(post.id)
            .acting_as_staff(&staff(role).await?)
            .await
            .assert_halogen()
            .equals("actionStates.add-comment.url", add_comment.clone());
    }
    // The post's author and a viewer read the post, but the comment form would refuse them.
    for reader in [author, staff(Role::Viewer).await?] {
        app.halogen()
            .tenant(&forge)
            .show::<PostResource>(post.id)
            .acting_as_staff(&reader)
            .await
            .assert_halogen()
            .missing("actionStates.add-comment");
        app.halogen()
            .tenant(&forge)
            .create::<CommentResource>()
            .acting_as_staff(&reader)
            .await
            .assert_forbidden();
    }
    Ok(())
}

/// The request as the panel's page sends it: an Inertia visit from the list.
fn visit(request: TestRequest, user: &User, version: &str) -> TestRequest {
    request
        .acting_as_staff(user)
        .from("/admin/forge/posts")
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .header("accept", "text/html, application/xhtml+xml")
}

/// The panel's asset version, which an Inertia visit sends.
async fn version(app: &Application, user: &User) -> String {
    let page = app.get("/admin/forge").acting_as_staff(user).await;
    page.assert_inertia().page().version.clone()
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
            .is_some_and(|body| body.starts_with("Please try again in ")),
        "{toast}"
    );
}

#[laravel::test]
async fn a_record_action_over_its_rate_limit_is_a_429_with_a_toast(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let other = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let version = version(&app, &editor).await;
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

#[laravel::test]
async fn a_bulk_action_over_its_rate_limit_is_a_429_with_a_toast(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let draft = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let version = version(&app, &editor).await;
    let publish = || {
        visit(
            app.halogen()
                .tenant(&forge)
                .call_bulk_action::<PostResource, PublishSelected>([draft.id], ()),
            &editor,
            &version,
        )
    };

    for _ in 0..10 {
        publish().await.assert_redirect();
    }
    assert_throttled(&publish().await);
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
impl HandedPostResource {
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

impl Action<HandedPostResource> for HandOverByDefault {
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

impl Action<HandedPostResource> for HandOverTransformed {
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
        .run_action(user, &post.id.to_string(), action, input, None, &related, true)
        .await
}

#[laravel::test]
async fn a_modal_select_checks_the_value_its_default_and_dehydration_give(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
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
impl ContestedPostResource {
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

impl Action<ContestedPostResource> for PublishContested {
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition
    }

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

impl BulkAction<ContestedPostResource> for PublishContestedSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        hand_over_and_authorize(user, post).await
    }

    async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
        post.update().published(true).await
    }
}

/// An author who publishes their own post, and the editor whom a concurrent write hands it to.
async fn contested() -> laravel::Result<(User, User, Post)> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    Ok((author, editor, post))
}

#[laravel::test]
async fn a_record_action_checks_the_record_again_once_it_holds_its_lock(_app: Application) -> laravel::Result<()> {
    let (author, editor, post) = contested().await?;

    let ran = ContestedPostResource::new()
        .run_action(
            &author,
            &post.id.to_string(),
            "publish-contested",
            Map::new(),
            None,
            &[],
            true,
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
        .run_bulk_action(
            &author,
            "publish-contested-selected",
            &[post.id.to_string()],
            Default::default(),
            Map::new(),
            &[],
            true,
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
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let other = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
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
        .acting_as_staff(&author)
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
        .acting_as_staff(&author)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Copied the category to 1 posts.");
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
        .acting_as_staff(&author)
        .await
        .assert_status(422);
    Ok(())
}
