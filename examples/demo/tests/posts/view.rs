//! A post's View page shows its related records through their resources, as its list and form do:
//! the author through the staff list, which moderators may not open, and the tags and comments
//! through theirs.

use app::admin::resources::PostResource;
use app::models::{Comment, Post, Tag, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_moderator_sees_the_tags_and_comments_of_a_post_but_not_its_author(app: Application) -> laravel::Result<()> {
    let author = create!(User::factory().author() { name: "Ann Author" }).await?;
    let moderator = User::factory().moderator().create().await?;
    let post = create!(Post::factory() { user: &author }).await?;
    let rust = create!(Tag {
        name: "Rust",
        handle: "rust"
    })
    .await?;
    post.tags().attach([&rust]).await?;
    create!(Comment::factory() { post: &post, body: "First!" }).await?;

    let view = app
        .halogen()
        .show::<PostResource>(post.id)
        .acting_as(&moderator)
        .await
        .assert_halogen();
    // Moderators have no staff list, so the author's entry shows its placeholder.
    view.equals("record.user__name", json!(null))
        .equals("record.tags__handle", json!(["rust"]));
    view.reload_only(&["lazyEntries.activity"])
        .await
        .equals("lazyEntries.activity.values.comments.0.values.body", "First!");
    Ok(())
}

#[laravel::test]
async fn an_author_sees_their_own_name_on_their_post(app: Application) -> laravel::Result<()> {
    let author = create!(User::factory().author() { name: "Ann Author" }).await?;
    let post = create!(Post::factory() { user: &author }).await?;

    app.halogen()
        .show::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.user__name", "Ann Author");
    Ok(())
}
