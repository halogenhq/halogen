//! The newsroom's posts in realtime: a save of a post tells the other browsers that show it, by the
//! IDs of the post and of its editor alone, a post's edit form follows those saves and shows who
//! else has the post open, on a presence channel that the post's own policy guards, and an editor
//! who publishes a contributor's post shows its author a toast in the panel.

use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{Post, Publication, Role, User};
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::Application;
use laravel::broadcast;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::edit_of;
use crate::support::{anvil, forge, staff};

/// The application as it runs with Reverb.
fn with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "forge"),
            ("REVERB_APP_KEY", "forge-key"),
            ("REVERB_APP_SECRET", "forge-secret"),
            ("REVERB_HOST", "ws.theforge.test"),
            ("REVERB_PORT", "443"),
            ("REVERB_SCHEME", "https"),
        ])
        .create()
}

/// The answer of `publication`'s endpoint, under the panel, to `user`'s subscription to the presence
/// channel of `post` under that title.
async fn join(app: &Application, user: &User, publication: &Publication, post: &Post) -> TestResponse {
    app.post(format!("/admin/{}/broadcasting/auth", publication.slug))
        .json(json!({
            "socket_id": "1234.5678",
            "channel_name": format!("presence-halogen.admin.{}.posts.{}", publication.slug, post.id),
        }))
        .acting_as_past_challenge(user)
        .await
}

#[laravel::test]
async fn a_save_tells_the_other_browsers_by_the_ids_of_the_post_and_its_editor(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor, title: "Hello" })
        .recycle(&forge)
        .await?;
    let broadcasts = broadcast::fake();

    let mut renamed = post.clone();
    renamed.title = "Hello, world".into();
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&renamed))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    broadcasts.assert_record_broadcast::<PostResource, User>(post.id);
    assert!(
        broadcasts.broadcast_named("halogen.navigation-badges").is_empty(),
        "the posts have no badge"
    );
    let sent = broadcasts.broadcast_named("RecordsChanged");
    assert_eq!(
        sent[0].payload,
        json!({
            "panel": "/admin",
            "tenant": "forge",
            "resource": "posts",
            "keys": [post.id],
            "actor": editor.id,
            "deleted": false,
        }),
        "the broadcast carries the IDs of the post and its editor, never its title"
    );
    assert_eq!(
        sent[0].channels,
        [
            "private-halogen.admin.forge.posts",
            &format!("private-halogen.admin.forge.posts.{}", post.id)
        ]
    );
    Ok(())
}

#[laravel::test]
async fn a_delete_tells_the_open_forms_that_the_post_is_gone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor, title: "Hello" })
        .recycle(&forge)
        .await?;
    let broadcasts = broadcast::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, DeleteAction>(post.id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    broadcasts.assert_record_broadcast::<PostResource, User>(post.id);
    let sent = broadcasts.broadcast_named("RecordsChanged");
    assert!(
        sent.iter().any(|sent| sent.payload["deleted"] == json!(true)),
        "{:#?}",
        sent.iter().map(|sent| &sent.payload).collect::<Vec<_>>()
    );
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn the_post_form_reloads_the_post_on_its_channel_and_names_its_presence(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor, title: "Hello" })
        .recycle(&forge)
        .await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let channel = format!("halogen.admin.forge.posts.{}", post.id);
    page.equals("presence", json!(channel));
    let live = &page.page().metadata.live_props;
    let record = live
        .get("record")
        .unwrap_or_else(|| panic!("the post is live: {live:?}"));
    assert_eq!(record.listeners[0].channel.name, channel);
    assert_eq!(record.listeners[0].events, ["RecordsChanged"]);
    Ok(())
}

#[laravel::test]
async fn without_reverb_the_post_form_is_neither_live_nor_present(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor, title: "Hello" })
        .recycle(&forge)
        .await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    page.missing("presence");
    assert!(!page.page().metadata.live_props.contains_key("record"));
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn the_posts_presence_shows_its_editors_by_name_and_follows_its_policy(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor, title: "Hello" })
        .recycle(&forge)
        .await?;

    let response = join(&app, &editor, &forge, &post).await;
    response.assert_ok();
    let grant: Value = response.json();
    let member: Value = serde_json::from_str(grant["channel_data"].as_str().unwrap_or_default())?;
    // The others see the editor as the panel names them, with their role, never their email address.
    assert_eq!(
        member,
        json!({
            "user_id": editor.id.to_string(),
            "user_info": {
                "id": editor.id,
                "name": format!("{} (Editor)", editor.name),
                "avatarUrl": editor.avatar_url(),
            },
        })
    );

    // A contributor reaches only their own posts, and so only their presence.
    let contributor = staff(Role::Contributor).await?;
    join(&app, &contributor, &forge, &post).await.assert_forbidden();
    let own = create!(Post::factory() { user: &contributor, title: "Mine" })
        .recycle(&forge)
        .await?;
    join(&app, &contributor, &forge, &own).await.assert_ok();
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn a_titles_channels_answer_its_own_staff_alone(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = staff(Role::Editor).await?;
    let theirs = User::factory().has(User::publications, &anvil).create().await?;
    let post = create!(Post::factory() { user: &theirs, title: "Firmware notes" })
        .recycle(&anvil)
        .await?;
    let subscribe = |endpoint: &str, channel: String| {
        app.post(endpoint)
            .json(json!({ "socket_id": "1234.5678", "channel_name": channel }))
            .acting_as_past_challenge(&editor)
    };

    // The Forge's editor hears The Forge's posts, at The Forge's endpoint alone.
    let forge_posts = "private-halogen.admin.forge.posts".to_owned();
    subscribe("/admin/forge/broadcasting/auth", forge_posts.clone())
        .await
        .assert_ok();
    subscribe("/admin/broadcasting/auth", forge_posts)
        .await
        .assert_forbidden();
    // The Anvil's endpoint doesn't exist for them, The Forge's refuses The Anvil's channels, and The
    // Anvil's post is no record of The Forge's.
    join(&app, &editor, &anvil, &post).await.assert_not_found();
    subscribe(
        "/admin/forge/broadcasting/auth",
        "private-halogen.admin.anvil.posts".to_owned(),
    )
    .await
    .assert_forbidden();
    join(&app, &editor, &forge, &post).await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn publishing_a_contributors_post_shows_its_author_a_toast(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let contributor = staff(Role::Contributor).await?;
    let post = create!(Post::factory() { user: &contributor, title: "Hello" })
        .recycle(&forge)
        .await?;
    let broadcasts = broadcast::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    broadcasts
        .assert_notification_broadcast(&contributor, "Published")
        .assert_record_broadcast::<PostResource, User>(post.id);
    assert!(
        broadcasts
            .broadcast_named("halogen.notification")
            .iter()
            .all(|sent| !sent.channels.contains(&format!("private-halogen-user.{}", editor.id))),
        "the editor isn't told of their own publish"
    );
    Ok(())
}
