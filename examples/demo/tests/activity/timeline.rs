//! A post's timeline on its View page: it loads only when asked for, and shows each viewer the
//! changes to the fields that they may see now.

use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{Post, Role};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::edit_of;
use crate::support::{ActingAsStaff, draft, forge, staff};

/// The timeline's entry of `event` in the page's `activity` prop.
fn timeline_entry<'a>(timeline: &'a AssertableHalogenPage<()>, event: &str) -> &'a Value {
    timeline
        .prop("activity.data")
        .and_then(Value::as_array)
        .and_then(|entries| entries.iter().find(|entry| entry["event"] == event))
        .unwrap_or_else(|| panic!("expected a `{event}` entry in the timeline"))
}

#[laravel::test]
async fn a_writers_fee_is_in_the_admins_timeline_and_never_in_a_viewers_props(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let viewer = staff(Role::Viewer).await?;
    let contributor = staff(Role::Contributor).await?;
    let post = draft(&contributor, "Field notes from Da Nang").await?;

    // The editor-in-chief sets what the magazine pays the freelance writer.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::fee, 1_500_000))
        .acting_as_staff(&admin)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&post.id, |entry| {
            entry.event == ActivityEvent::Updated
                && entry.change("fee").is_some_and(|change| change.new == json!(1_500_000))
        })
        .await;

    // The timeline is an optional prop: the page sends it only when its section asks.
    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen();
    view.equals("hasActivity", true).missing("activity").equals(
        "activityUrl",
        format!(
            "http://localhost/admin/forge/activity?filter[resource][]=posts&search={}",
            post.id
        ),
    );
    let timeline = view.reload_only(&["activity"]).await;
    let updated = timeline_entry(&timeline, "updated");
    assert_eq!(updated["kind"], "updated");
    assert_eq!(updated["actor"]["id"], json!(admin.id));
    assert_eq!(updated["changes"][0]["field"], "fee");
    assert_eq!(
        (&updated["changes"][0]["old"], &updated["changes"][0]["new"]),
        (&json!(null), &json!(1_500_000))
    );

    // A board member reads the same timeline, narrowed to the fields that they may see: the fee is
    // in neither the page nor its timeline.
    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_staff(&viewer)
        .await
        .assert_halogen();
    let timeline = view.reload_only(&["activity"]).await;
    assert_eq!(timeline_entry(&timeline, "updated")["changes"], json!([]));
    for page in [&view, &timeline] {
        let props = serde_json::to_string(&page.page().props)?;
        assert!(
            !props.contains("1500000") && !props.contains("\"fee\""),
            "a viewer's props hold the fee: {props}"
        );
    }
    Ok(())
}

#[laravel::test]
async fn the_timeline_shows_the_writers_edit_and_the_editors_publish(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let post = draft(&author, "Ownership, explained").await?;

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Ownership, explained again"))
        .acting_as_staff(&author)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&post.id, |entry| {
            entry.event == ActivityEvent::action::<Publish>()
                && entry.actor.as_ref().is_some_and(|actor| actor.id == editor.id)
        })
        .await;

    let timeline = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .reload_only(&["activity"])
        .await;
    let updated = timeline_entry(&timeline, "updated");
    assert_eq!(updated["label"], "Updated");
    assert_eq!(updated["actor"]["id"], json!(author.id));
    assert_eq!(updated["changes"][0]["label"], "Title");
    let published = timeline_entry(&timeline, "publish");
    assert_eq!(
        (&published["kind"], &published["label"]),
        (&json!("action"), &json!("Publish"))
    );
    assert_eq!(published["actor"]["id"], json!(editor.id));
    // The reindex that the save started is the job's own entry, under its own name.
    assert_eq!(timeline_entry(&timeline, "reindexed")["kind"], "action");
    Ok(())
}
