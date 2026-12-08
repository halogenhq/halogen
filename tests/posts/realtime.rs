//! The newsroom's posts in realtime: a save of a post tells the other browsers that show it, by its
//! IDs alone, and an editor who publishes a contributor's post shows its author a toast in the panel.

use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::broadcast;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::edit_of;

#[laravel::test]
async fn a_save_tells_the_other_browsers_by_the_posts_ids(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let post = create!(Post::factory() { user: &editor, title: "Hello" }).await?;
    let broadcasts = broadcast::fake();

    let mut renamed = post.clone();
    renamed.title = "Hello, world".into();
    app.halogen()
        .update::<PostResource>(post.id, edit_of(&renamed))
        .acting_as(&editor)
        .await
        .assert_redirect();

    broadcasts.assert_record_broadcast::<PostResource, User>(post.id);
    let sent = broadcasts.broadcast_named("RecordsChanged");
    assert_eq!(
        sent[0].payload,
        json!({ "panel": "/admin", "resource": "posts", "key": post.id }),
        "the broadcast carries the post's IDs, never its title"
    );
    assert_eq!(
        sent[0].channels,
        [
            "private-halogen.admin.posts",
            &format!("private-halogen.admin.posts.{}", post.id)
        ]
    );
    Ok(())
}

#[laravel::test]
async fn publishing_a_contributors_post_shows_its_author_a_toast(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let contributor = User::factory().contributor().create().await?;
    let post = create!(Post::factory() { user: &contributor, title: "Hello" }).await?;
    let broadcasts = broadcast::fake();

    app.halogen()
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as(&editor)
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
