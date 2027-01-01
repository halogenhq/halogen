//! `SubmitForReview` (T16.9), one action of both panels: a writer sends their draft to the editors from its row on
//! Posts in `/admin`, and a contributor from the primary button of its edit page in the portal, which words it in
//! Vietnamese from `lang/vi.json`. Its rule turns away a post that the editors already have in both, and a
//! panel that lists it nowhere doesn't run it.

use app::admin::actions::{Approve, SubmitForReview};
use app::admin::resources::{CommentResource, PostResource};
use app::models::{Post, Publication, Role, Stage, User};
use app::write::{DraftResource, Write};
use halogen::testing::prelude::*;
use halogen::{Color, Notification, NotificationAction, schema};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

/// A writer of The Forge, with The Forge.
async fn forge_writer(role: Role) -> laravel::Result<(Publication, User)> {
    Ok((forge().await?, staff(role).await?))
}

/// A post of The Forge that `writer` writes, at `stage`.
async fn post(forge: &Publication, writer: &User, title: &str, stage: Stage) -> laravel::Result<Post> {
    create!(Post::factory().stage(stage) { publication: forge, user: writer, title: title }).await
}

#[laravel::test]
async fn a_writer_sends_their_draft_to_the_editors_from_its_row(app: Application) -> laravel::Result<()> {
    let (forge, writer) = forge_writer(Role::Contributor).await?;
    let draft = post(&forge, &writer, "Rust on the ESP32", Stage::Draft).await?;
    let in_review = post(&forge, &writer, "Embassy", Stage::InReview).await?;
    let admin = app.halogen().tenant(&forge);

    admin
        .index::<PostResource>()
        .acting_as_past_challenge(&writer)
        .await
        .assert_halogen()
        .assert_record_action_visible::<SubmitForReview>(draft.id)
        .assert_record_action_hidden::<SubmitForReview>(in_review.id);

    admin
        .call_action::<PostResource, SubmitForReview>(draft.id, ())
        .acting_as_past_challenge(&writer)
        .from(&admin.index_url::<PostResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("toasts.0.title", "Sent for review")
        .flash("toasts.0.body", "Rust on the ESP32")
        .flash("toasts.0.status", "success");
    assert_eq!(Post::find_or_fail(draft.id).await?.stage, Stage::InReview);
    Ok(())
}

#[laravel::test]
async fn a_contributor_sends_their_draft_from_its_edit_page_in_the_portal(app: Application) -> laravel::Result<()> {
    let (forge, writer) = forge_writer(Role::Contributor).await?;
    let draft = post(&forge, &writer, "Rust on the ESP32", Stage::Draft).await?;
    let portal = app.halogen().panel::<Write>().tenant(&forge);

    portal
        .edit::<DraftResource>(draft.id)
        .acting_as(&writer)
        .await
        .assert_halogen()
        .assert_header_action_visible::<SubmitForReview>()
        .assert_action_has_label::<SubmitForReview>("Gửi biên tập viên duyệt")
        .assert_action_has_color::<SubmitForReview>(Color::Primary);

    // The same confirmation and toast as in `/admin`.
    portal
        .call_action::<DraftResource, SubmitForReview>(draft.id, ())
        .acting_as(&writer)
        .from(&portal.edit_url::<DraftResource>(draft.id))
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("toasts.0.title", "Đã gửi duyệt")
        .flash("toasts.0.body", "Rust on the ESP32")
        .flash("toasts.0.status", "success");
    assert_eq!(Post::find_or_fail(draft.id).await?.stage, Stage::InReview);
    Ok(())
}

#[laravel::test]
async fn a_post_already_in_review_or_another_writers_stays_where_it_is_in_both_panels(
    app: Application,
) -> laravel::Result<()> {
    let (forge, writer) = forge_writer(Role::Author).await?;
    let colleague = staff(Role::Author).await?;
    let in_review = post(&forge, &writer, "Embassy", Stage::InReview).await?;
    let theirs = post(&forge, &colleague, "Their draft", Stage::Draft).await?;
    let admin = app.halogen().tenant(&forge);
    let portal = app.halogen().panel::<Write>().tenant(&forge);

    admin
        .call_action::<PostResource, SubmitForReview>(in_review.id, ())
        .acting_as_past_challenge(&writer)
        .await
        .assert_forbidden();
    portal
        .call_action::<DraftResource, SubmitForReview>(in_review.id, ())
        .acting_as(&writer)
        .await
        .assert_forbidden();
    // A writer reaches no colleague's post at all.
    admin
        .call_action::<PostResource, SubmitForReview>(theirs.id, ())
        .acting_as_past_challenge(&writer)
        .await
        .assert_not_found();
    portal
        .call_action::<DraftResource, SubmitForReview>(theirs.id, ())
        .acting_as(&writer)
        .await
        .assert_not_found();
    assert_eq!(Post::find_or_fail(theirs.id).await?.stage, Stage::Draft);
    Ok(())
}

#[laravel::test]
async fn a_panel_without_the_posts_list_runs_none_of_its_actions(app: Application) -> laravel::Result<()> {
    let (forge, writer) = forge_writer(Role::Contributor).await?;
    let draft = post(&forge, &writer, "Rust on the ESP32", Stage::Draft).await?;

    app.halogen()
        .panel::<Write>()
        .tenant(&forge)
        .call_action::<PostResource, SubmitForReview>(draft.id, ())
        .acting_as(&writer)
        .await
        .assert_not_found();
    assert_eq!(Post::find_or_fail(draft.id).await?.stage, Stage::Draft);
    Ok(())
}

#[laravel::test]
async fn a_toasts_button_sends_a_draft_under_the_actions_policy(app: Application) -> laravel::Result<()> {
    let (forge, writer) = forge_writer(Role::Contributor).await?;
    let draft = post(&forge, &writer, "Rust on the ESP32", Stage::Draft).await?;
    // A listener that the draft's request ran would build the toast under The Forge.
    let (submit, approve) = app
        .halogen::<User>()
        .tenant(&forge)
        .scope(async || {
            Ok((
                NotificationAction::new("Submit for review").run::<PostResource, SubmitForReview>(&draft.id)?,
                NotificationAction::new("Approve").run::<CommentResource, Approve>(&1),
            ))
        })
        .await?;
    // `Approve` runs on the comment as the moderator saw it, which a toast doesn't say.
    assert!(approve.is_err_and(|error| error.to_string().contains("requires the version")));
    let toast = schema::Notification::from(Notification::new("A draft is finished").actions([submit.close()]));
    let url = toast.actions[0].run_url.clone().unwrap_or_default();
    assert_eq!(
        url,
        format!(
            "http://localhost/admin/forge/posts/{}/actions/submit-for-review",
            draft.id
        )
    );
    assert!(toast.actions[0].close);

    // The button posts to the action's own endpoint, which refuses whom its policy refuses.
    app.post(&url)
        .acting_as_past_challenge(&staff(Role::Moderator).await?)
        .json(json!({}))
        .await
        .assert_forbidden();
    assert_eq!(Post::find_or_fail(draft.id).await?.stage, Stage::Draft);

    app.post(&url)
        .acting_as_past_challenge(&writer)
        .json(json!({}))
        .from("/admin/forge/posts")
        .await
        .assert_redirect_back();
    assert_eq!(Post::find_or_fail(draft.id).await?.stage, Stage::InReview);
    Ok(())
}
