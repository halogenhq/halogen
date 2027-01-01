//! An editor restores a post's headline and teaser from its timeline after a bad edit, through the
//! post's own write path, and a reader who may not update the post is offered no restore.

use app::admin::resources::PostResource;
use app::models::{Post, Role};
use halogen::testing::prelude::*;
use halogen::testing::{ActivityEvent, AssertableHalogenPage};
use laravel::foundation::Providers;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{draft, edit_of, forge, staff};

/// The timeline's entry that changed `field`, newest first.
fn entry_changing<'a>(timeline: &'a AssertableHalogenPage<()>, field: &str) -> &'a Value {
    timeline
        .prop("activity.data")
        .and_then(Value::as_array)
        .and_then(|entries| {
            entries.iter().find(|entry| {
                entry["changes"]
                    .as_array()
                    .is_some_and(|changes| changes.iter().any(|change| change["field"] == field))
            })
        })
        .unwrap_or_else(|| panic!("expected an entry changing `{field}` in the timeline"))
}

#[laravel::test]
async fn an_editor_restores_the_headline_and_teaser_and_keeps_a_later_change(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let post = draft(&author, "Ownership, explained").await?;

    let bad = edit_of(&post)
        .set(Post::title, "Ownership, explaned!!")
        .set(Post::excerpt, Some("Click here.".to_owned()));
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, bad)
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let edited = Post::find_or_fail(post.id).await?;
    let later = edit_of(&edited).set(Post::seo_title, Some("Ownership in Rust".to_owned()));
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, later)
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect();

    let timeline = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .reload_only(&["activity"])
        .await;
    let entry = entry_changing(&timeline, "title");
    let restore = entry["restoreUrl"]
        .as_str()
        .expect("the editor may restore the bad edit")
        .to_owned();
    let restored_from = entry["id"].as_str().unwrap().to_owned();

    let preview = app
        .get(&restore)
        .header("accept", "application/json")
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok()
        .json();
    let fields: Vec<&str> = preview["changes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|change| change["field"].as_str())
        .collect();
    assert_eq!(fields, ["title", "excerpt"]);
    assert_eq!(preview["changes"][0]["new"], post.title);

    app.post(&restore)
        .header("if-match", preview["version"].as_str().expect("the post's version"))
        .json(json!({ "fields": ["title", "excerpt"] }))
        .acting_as_past_challenge(&editor)
        .from(&format!("/admin/forge/posts/{}", post.id))
        .await
        .assert_redirect();
    let restored = Post::find_or_fail(post.id).await?;
    assert_eq!(
        (
            restored.title.as_str(),
            &restored.excerpt,
            restored.seo_title.as_deref()
        ),
        (post.title.as_str(), &post.excerpt, Some("Ownership in Rust"))
    );
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&post.id, |logged| {
            logged.event == ActivityEvent::ValuesRestored
                && logged.restored_from.as_deref() == Some(restored_from.as_str())
                && logged.changed(Post::title)
                && !logged.changed(Post::seo_title)
        })
        .await;
    Ok(())
}

const DESK: &str = "http://desk.example.com";

fn two_panels_at_one_path() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().domain("desk.example.com").path("/"));
            providers.add(app::write::panel().domain("write.example.com").path("/"));
        })
        .create()
}

#[laravel::test(app = two_panels_at_one_path)]
async fn a_panel_that_shares_its_path_restores_its_own_change(app: Application) -> laravel::Result<()> {
    forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Ownership, explained").await?;
    let url = format!("{DESK}/forge/posts/{}", post.id);
    app.patch(&url)
        .header("if-match", "*")
        .json(json!({ "title": "Ownership, explaned!!" }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    let page = app.get(&url).acting_as_past_challenge(&editor).await;
    let timeline = page.assert_halogen().reload_only(&["activity"]).await;
    let restore = entry_changing(&timeline, "title")["restoreUrl"]
        .as_str()
        .expect("the editor may restore the edit")
        .to_owned();
    let restore = if restore.starts_with('/') {
        format!("{DESK}{restore}")
    } else {
        restore
    };
    let preview = app
        .get(&restore)
        .header("accept", "application/json")
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok()
        .json();
    app.post(&restore)
        .header("if-match", preview["version"].as_str().expect("the post's version"))
        .json(json!({ "fields": ["title"] }))
        .acting_as_past_challenge(&editor)
        .from(&url)
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.title, post.title);

    let page = app.get(&url).acting_as_past_challenge(&editor).await;
    let timeline = page.assert_halogen().reload_only(&["activity"]).await;
    assert!(entry_changing(&timeline, "title")["restoredFrom"].is_object());
    Ok(())
}

#[laravel::test]
async fn a_reader_who_may_not_update_the_post_is_offered_no_restore(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&editor, "Ownership, explained").await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Ownership, explaned!!"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    let timeline = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .reload_only(&["activity"])
        .await;
    let entry = entry_changing(&timeline, "title");
    assert!(
        entry.get("restoreUrl").is_none(),
        "a moderator is offered a restore: {entry}"
    );
    assert!(entry["changes"][0].get("restorable").is_none());

    let restore = format!(
        "/admin/forge/posts/{}/activity/{}/restore",
        post.id,
        entry["id"].as_str().unwrap()
    );
    app.post(&restore)
        .json(json!({ "fields": ["title"] }))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_forbidden();
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Ownership, explaned!!");
    Ok(())
}
