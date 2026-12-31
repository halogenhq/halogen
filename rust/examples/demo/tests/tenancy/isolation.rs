//! An editor of The Forge reaches nothing of The Anvil's through any request of the staff's panel, for each of the
//! records that a title owns: its posts, sections, tags, newsletter issues and readers, and the comments on its
//! posts. A create under The Forge saves a record of The Forge, whatever title the request names, and refuses a
//! section, a parent section, a post or an issue's story of The Anvil.

use app::admin::resources::{
    CategoryResource, CommentResource, IssueResource, PostResource, SubscriberResource, TagResource,
};
use app::models::{
    Category, Comment, CommentStatus, Issue, IssueSection, IssueStatus, Post, Publication, Role, StoryBlock,
    Subscriber, SubscriberStatus, Tag, User,
};
use halogen::Status;
use halogen::testing::prelude::*;
use halogen::testing::{assert_tenant_isolation, assert_tenant_owns};
use laravel::db::{self, Json};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{anvil, forge, staff};

/// The titles, with an editor of The Forge alone.
async fn forge_editor() -> laravel::Result<(Publication, Publication, User)> {
    Ok((forge().await?, anvil().await?, staff(Role::Editor).await?))
}

#[laravel::test]
async fn the_anvils_posts_stay_out_of_the_forges_reach(app: Application) -> laravel::Result<()> {
    let (forge, anvil, editor) = forge_editor().await?;
    let post = create!(Post::factory() { publication: &anvil, title: "Rust on the RP2350" }).await?;
    let section = create!(Category::factory() { publication: &anvil, name: "Microcontrollers" }).await?;

    assert_tenant_isolation::<PostResource, _>(&app, &editor, &forge, &post).await?;
    assert_tenant_owns::<PostResource, _>(
        &app,
        &editor,
        &forge,
        FormData::new()
            .set(Post::title, "Async closures in practice")
            .set(Post::publication_id, anvil.id),
        [FormData::new()
            .set(Post::title, "Embassy on the RP2350")
            .set(Post::category_id, Some(section.id))],
    )
    .await
}

#[laravel::test]
async fn the_anvils_sections_stay_out_of_the_forges_reach(app: Application) -> laravel::Result<()> {
    let (forge, anvil, editor) = forge_editor().await?;
    let section = create!(Category::factory() { publication: &anvil, name: "Microcontrollers" }).await?;

    assert_tenant_isolation::<CategoryResource, _>(&app, &editor, &forge, &section).await?;
    assert_tenant_owns::<CategoryResource, _>(
        &app,
        &editor,
        &forge,
        FormData::new()
            .set(Category::name, "Compilers")
            .set(Category::slug, "compilers")
            .set(Category::publication_id, anvil.id),
        [FormData::new()
            .set(Category::name, "Boards")
            .set(Category::slug, "boards")
            .set(Category::parent_id, Some(section.id))],
    )
    .await
}

#[laravel::test]
async fn the_anvils_tags_stay_out_of_the_forges_reach(app: Application) -> laravel::Result<()> {
    let (forge, anvil, editor) = forge_editor().await?;
    let tag = create!(Tag::factory() { publication: &anvil, name: "Soldering", handle: "soldering" }).await?;

    assert_tenant_isolation::<TagResource, _>(&app, &editor, &forge, &tag).await?;
    assert_tenant_owns::<TagResource, _>(
        &app,
        &editor,
        &forge,
        FormData::new()
            .set(Tag::name, "Lifetimes")
            .set(Tag::handle, "lifetimes")
            .set(Tag::publication_id, anvil.id),
        [],
    )
    .await
}

#[laravel::test]
async fn an_index_over_every_title_tells_nothing_of_the_anvils_tag(app: Application) -> laravel::Result<()> {
    let (forge, anvil, editor) = forge_editor().await?;
    create!(Tag::factory() { publication: &anvil, name: "Soldering", handle: "soldering" }).await?;
    let own = create!(Tag::factory() { publication: &forge, name: "Lifetimes", handle: "lifetimes" }).await?;
    db::default_connection()?
        .schema()
        .alter("post_tags", |table| {
            table.unique("handle");
        })
        .await?;
    let theirs = || {
        FormData::new()
            .set(Tag::name, "Boards")
            .set(Tag::handle, "soldering")
    };
    let panel = app.halogen().tenant(&forge);

    for save in [
        panel.store::<TagResource>(theirs()),
        panel.update::<TagResource>(own.id, theirs()),
    ] {
        save.acting_as_past_challenge(&editor)
            .from("/admin/forge/tags")
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(
                Status::Danger,
                "Something went wrong, so nothing was saved. Try again.",
            );
    }
    let handles = Tag::query().order_by(Tag::id).pluck(Tag::handle).await?;
    assert_eq!(handles, ["soldering", "lifetimes"]);
    Ok(())
}

#[laravel::test]
async fn the_anvils_issues_stay_out_of_the_forges_reach(app: Application) -> laravel::Result<()> {
    let (forge, anvil, editor) = forge_editor().await?;
    let issue = create!(Issue::factory() { publication: &anvil, number: 7, subject: "Boards of the month" }).await?;
    let theirs = create!(Post::factory() { publication: &anvil, title: "Rust on the RP2350" }).await?;
    let story = |post_id| {
        Json(vec![IssueSection::Story(StoryBlock {
            post_id,
            title: "Rust on the RP2350".into(),
            summary: "Two cores, and a driver for each.".into(),
            url: "https://theforge.example/posts/rust-on-the-rp2350".into(),
        })])
    };

    assert_tenant_isolation::<IssueResource, _>(&app, &editor, &forge, &issue).await?;
    assert_tenant_owns::<IssueResource, _>(
        &app,
        &editor,
        &forge,
        FormData::new()
            .set(Issue::number, 1)
            .set(Issue::subject, "Rust 1.92 lands")
            .set(Issue::status, IssueStatus::Draft)
            .set(Issue::publication_id, anvil.id),
        [FormData::new()
            .set(Issue::number, 2)
            .set(Issue::subject, "Rust 1.93 lands")
            .set(Issue::status, IssueStatus::Draft)
            .set(Issue::sections, story(Some(theirs.id)))],
    )
    .await
}

#[laravel::test]
async fn the_anvils_readers_stay_out_of_the_forges_reach(app: Application) -> laravel::Result<()> {
    let (forge, anvil, editor) = forge_editor().await?;
    let reader = create!(Subscriber::factory() { publication: &anvil, email: "mai@example.com" }).await?;

    assert_tenant_isolation::<SubscriberResource, _>(&app, &editor, &forge, &reader).await?;
    // The list opens on the confirmed readers, and a new reader hasn't confirmed: the kit counts the list without
    // its filters.
    assert_tenant_owns::<SubscriberResource, _>(
        &app,
        &editor,
        &forge,
        FormData::new()
            .set(Subscriber::email, "an@example.com")
            .set(Subscriber::first_name, "An")
            .set(Subscriber::status, SubscriberStatus::Pending)
            .set(Subscriber::publication_id, anvil.id),
        [],
    )
    .await
}

#[laravel::test]
async fn the_comments_on_the_anvils_posts_stay_out_of_the_forges_reach(app: Application) -> laravel::Result<()> {
    let (forge, anvil, editor) = forge_editor().await?;
    let ours = create!(Post::factory() { publication: &forge, title: "Async closures in practice" }).await?;
    let theirs = create!(Post::factory() { publication: &anvil, title: "Rust on the RP2350" }).await?;
    let comment = create!(Comment::factory() { post: &theirs, author_name: "Quang" }).await?;
    let comment_on = |post: &Post| {
        FormData::new()
            .set(Comment::post_id, post.id)
            .set(Comment::author_name, "Hoa")
            .set(Comment::author_email, "hoa@example.com")
            .set(Comment::body, "Which probe do you flash it with?")
            .set(Comment::status, CommentStatus::Pending)
    };

    assert_tenant_isolation::<CommentResource, _>(&app, &editor, &forge, &comment).await?;
    // A comment's title is its post's, so a comment on The Forge's own post is the create that must save.
    assert_tenant_owns::<CommentResource, _>(&app, &editor, &forge, comment_on(&ours), [comment_on(&theirs)]).await
}
