//! Each resource of The Forge that the staff run from its own pages, walked through its list, pages
//! and writes by the staff who run it, and refused to the staff whom its policy keeps out of it. A
//! meetup's agenda is walked under one meetup, whose Agenda page lists it.

#[path = "../support/mod.rs"]
mod support;

use app::admin::resources::{
    AgendaItemResource, CategoryResource, CommentResource, IssueResource, MeetupResource, PostResource, StaffResource,
    SubscriberResource, TagResource, VenueResource,
};
use app::models::{AgendaItem, Category, Comment, Issue, Meetup, Post, Role, Subscriber, Tag, User, Venue};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

#[laravel::test]
async fn editors_run_the_posts_that_moderators_and_viewers_read(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (moderator, viewer) = (staff(Role::Moderator).await?, staff(Role::Viewer).await?);
    // A new post's author is the staff member who writes it, so the smoke test's posts are the editor's.
    let post = async || Post::factory().for_(Post::user, &editor).recycle(&forge).create().await;
    assert_resource_smoke::<PostResource>(&app, &editor, [&moderator, &viewer], post).await
}

#[laravel::test]
async fn editors_keep_the_sections_and_contributors_see_none(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (contributor, viewer) = (staff(Role::Contributor).await?, staff(Role::Viewer).await?);
    assert_resource_smoke::<CategoryResource>(&app, &editor, [&contributor, &viewer], async || {
        Category::factory().recycle(&forge).create().await
    })
    .await
}

#[laravel::test]
async fn editors_curate_the_tags_and_contributors_see_none(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (contributor, viewer) = (staff(Role::Contributor).await?, staff(Role::Viewer).await?);
    assert_resource_smoke::<TagResource>(&app, &editor, [&contributor, &viewer], async || {
        Tag::factory().recycle(&forge).create().await
    })
    .await
}

#[laravel::test]
async fn editors_write_the_newsletter_that_viewers_read(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let viewer = staff(Role::Viewer).await?;
    assert_resource_smoke::<IssueResource>(&app, &editor, [&viewer], async || {
        Issue::factory().recycle(&forge).create().await
    })
    .await
}

#[laravel::test]
async fn moderators_moderate_the_comments_that_authors_read(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let (author, viewer) = (staff(Role::Author).await?, staff(Role::Viewer).await?);
    assert_resource_smoke::<CommentResource>(&app, &moderator, [&author, &viewer], async || {
        Comment::factory().recycle(&forge).create().await
    })
    .await
}

#[laravel::test]
async fn moderators_organise_the_meetups_that_viewers_read(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let viewer = staff(Role::Viewer).await?;
    assert_resource_smoke::<MeetupResource>(&app, &moderator, [&viewer], async || Meetup::factory().create().await)
        .await
}

#[laravel::test]
async fn editors_set_a_meetups_programme_that_moderators_read(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let moderator = staff(Role::Moderator).await?;
    let meetup = Meetup::factory().create().await?;
    let slot = async || AgendaItem::factory().for_(AgendaItem::meetup, &meetup).create().await;
    assert_nested_resource_smoke::<AgendaItemResource>(&app, &editor, meetup.id, [&moderator], slot).await
}

#[laravel::test]
async fn moderators_book_the_venues_that_viewers_read(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let viewer = staff(Role::Viewer).await?;
    assert_resource_smoke::<VenueResource>(&app, &moderator, [&viewer], async || Venue::factory().create().await).await
}

#[laravel::test]
async fn moderators_manage_the_subscribers_whom_viewers_never_see(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let (author, viewer) = (staff(Role::Author).await?, staff(Role::Viewer).await?);
    assert_resource_smoke::<SubscriberResource>(&app, &moderator, [&author, &viewer], async || {
        Subscriber::factory().recycle(&forge).create().await
    })
    .await
}

#[laravel::test]
async fn admins_manage_the_staff_whom_moderators_never_list(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let (editor, moderator) = (staff(Role::Editor).await?, staff(Role::Moderator).await?);
    assert_resource_smoke::<StaffResource>(&app, &admin, [&editor, &moderator], async || {
        User::factory().has(User::publications, &forge).create().await
    })
    .await
}
