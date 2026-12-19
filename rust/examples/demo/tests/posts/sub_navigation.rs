//! A post's pages beside its View and edit pages, which its sub-navigation lists: the Comments page,
//! where the moderators work through one post's thread, the Tags page and the SEO preview. Each member
//! of staff sees the pages that they may open, and a page they may not open is refused however they
//! reach it.

use app::admin::actions::{Approve, MarkAsSpam};
use app::admin::pages::SeoPreviewPage;
use app::admin::relation_managers::CommentsRelationManager;
use app::admin::resources::PostResource;
use app::models::{Comment, CommentStatus, Role, User};
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{Masthead, draft, forge, pending_comment, staff};

/// The labels of the items of a page's sub-navigation, and the one that is active.
fn pages(page: &AssertableHalogenPage) -> (Vec<String>, Option<String>) {
    let items = page
        .prop("subNavigation")
        .and_then(Value::as_array)
        .expect("the post's sub-navigation");
    let label = |item: &Value| item["label"].as_str().unwrap_or_default().to_owned();
    (
        items.iter().map(label).collect(),
        items.iter().find(|item| item["isActive"] == true).map(label),
    )
}

#[laravel::test]
async fn each_member_sees_the_post_pages_they_may_open(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let staff = Masthead::hire().await?;

    // Writers reach their own posts alone, so each opens one of theirs, and the others an author's.
    for (role, member) in staff.members() {
        let writer = if role.is_writer() { member } else { &staff.author };
        let post = draft(writer, "Ownership in practice").await?;
        let expected: &[&str] = match role {
            Role::Admin | Role::Editor | Role::Author => &["View", "Edit", "Comments", "Tags", "SEO preview"],
            // A contributor opens no View page, and so none of the pages beside it.
            Role::Contributor => &["Edit"],
            Role::Moderator | Role::Viewer => &["View", "Comments", "Tags", "SEO preview"],
        };
        let page = match role {
            Role::Contributor => app.halogen().tenant(&forge).edit::<PostResource>(post.id),
            _ => app.halogen().tenant(&forge).record_page::<SeoPreviewPage>(post.id),
        }
        .acting_as_past_challenge(member)
        .await
        .assert_halogen();
        let (labels, active) = pages(&page);
        assert_eq!(labels, expected, "{role:?}'s pages");
        let active = active.expect("the open page is marked");
        match role {
            Role::Contributor => assert_eq!(active, "Edit"),
            _ => assert_eq!(active, "SEO preview"),
        }
    }
    Ok(())
}

#[laravel::test]
async fn a_page_the_member_may_not_open_is_refused(app: Application) -> laravel::Result<()> {
    let contributor = staff(Role::Contributor).await?;
    let post = draft(&contributor, "Ownership in practice").await?;

    for page in ["comments", "tags", "seo-preview"] {
        app.get(format!("/admin/forge/posts/{}/{page}", post.id))
            .acting_as_past_challenge(&contributor)
            .await
            .assert_forbidden();
    }
    app.get(format!("/admin/forge/posts/{}/nothing-here", post.id))
        .acting_as_past_challenge(&staff(Role::Editor).await?)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_moderator_works_through_a_posts_comments_on_its_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Ownership in practice").await?;
    let comment = pending_comment(&post).await?;
    let spam = pending_comment(&post).await?;
    let elsewhere = pending_comment(&draft(&moderator, "Another post").await?).await?;
    let comments = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, CommentsRelationManager>(post.id);
    assert_eq!(comments.page_url(), format!("/admin/forge/posts/{}/comments", post.id));

    let page = comments
        .page()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    page.component("Halogen/Resources/Related")
        .equals("relation.name", "comments")
        .has(&format!("{}.recordActions.{}.approve", comments.prop(), comment.id));
    let shown: Vec<i64> = page
        .prop(&format!("{}.records.data", comments.prop()))
        .and_then(Value::as_array)
        .expect("the post's comments")
        .iter()
        .filter_map(|record| record["id"].as_i64())
        .collect();
    assert_eq!(shown.len(), 2);
    assert!(
        !shown.contains(&elsewhere.id),
        "another post's comment stays off the page"
    );

    comments
        .call_action::<Approve>(comment.id, ())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    comments
        .call_action::<MarkAsSpam>(spam.id, ())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    comments
        .call_action::<Approve>(elsewhere.id, ())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Approved);
    assert_eq!(Comment::find_or_fail(spam.id).await?.status, CommentStatus::Spam);
    assert_eq!(
        Comment::find_or_fail(elsewhere.id).await?.status,
        CommentStatus::Pending
    );

    // A viewer reads the thread, and the comment policy keeps its moderation from them.
    let viewer = staff(Role::Viewer).await?;
    comments
        .call_action::<Approve>(spam.id, ())
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();
    assert_eq!(Comment::find_or_fail(spam.id).await?.status, CommentStatus::Spam);
    Ok(())
}

#[laravel::test]
async fn a_posts_comments_badge_their_status_in_the_moderators_language(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let chi = create!(User::factory().role(Role::Moderator).has(User::publications, &forge) { locale: "vi" }).await?;
    let post = draft(&staff(Role::Author).await?, "Ownership in practice").await?;
    pending_comment(&post).await?;
    let comments = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, CommentsRelationManager>(post.id);
    let status = format!("{}.resource.table.columns.2", comments.prop());

    comments
        .page()
        .acting_as_past_challenge(&chi)
        .await
        .assert_halogen()
        .equals(&format!("{status}.name"), "status")
        .equals(&format!("{status}.labels.0.label"), "Chờ duyệt")
        .equals(&format!("{status}.colors.0.color"), "warning");
    comments
        .page()
        .acting_as_past_challenge(&staff(Role::Moderator).await?)
        .await
        .assert_halogen()
        .equals(&format!("{status}.labels.0.label"), "Pending");
    Ok(())
}
