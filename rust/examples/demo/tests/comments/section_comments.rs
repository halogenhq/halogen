//! A section's Comments page, which lists the comments on the section's posts through them, where its editor
//! moderates the whole section at once and files no comment.

use app::admin::actions::{Approve, MarkAsSpam};
use app::admin::relation_managers::SectionCommentsRelationManager;
use app::admin::resources::CategoryResource;
use app::models::{Category, Comment, CommentStatus, Post, Role, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{forge, pending_comment, staff};

#[laravel::test]
async fn a_sections_editor_moderates_the_comments_on_its_posts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let opinion = create!(Category::factory() { name: "Opinion pieces", slug: "opinion-pieces" })
        .recycle(&forge)
        .await?;
    let news = create!(Category::factory() { name: "Newsdesk", slug: "newsdesk" })
        .recycle(&forge)
        .await?;
    let column = create!(Post::factory() { user: &author, category_id: Some(opinion.id) })
        .recycle(&forge)
        .await?;
    let report = create!(Post::factory() { user: &author, category_id: Some(news.id) })
        .recycle(&forge)
        .await?;
    let comment = pending_comment(&column).await?;
    let spam = pending_comment(&column).await?;
    let elsewhere = pending_comment(&report).await?;
    let comments = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<CategoryResource, SectionCommentsRelationManager>(&opinion.slug);
    assert_eq!(comments.page_url(), "/admin/forge/categories/opinion-pieces/comments");
    app.halogen::<User>()
        .tenant(&forge)
        .scope(async || {
            let url = CategoryResource::relation_url::<SectionCommentsRelationManager>(&opinion.slug)?;
            assert!(url.ends_with(&comments.page_url()), "{url}");
            Ok(())
        })
        .await?;

    let page = comments.page().acting_as_past_challenge(&editor).await.assert_halogen();
    page.component("Halogen/Resources/Related")
        .equals(
            &format!("{}.resource.table.headerActions", comments.prop()),
            Value::Array(vec![]),
        )
        .has(&format!("{}.recordActions.{}.approve", comments.prop(), comment.id));
    let mut shown: Vec<i64> = page
        .prop(&format!("{}.records.data", comments.prop()))
        .and_then(Value::as_array)
        .expect("the section's comments")
        .iter()
        .filter_map(|record| record["id"].as_i64())
        .collect();
    shown.sort();
    assert_eq!(shown, [comment.id, spam.id], "only the section's comments");

    comments
        .call_action::<Approve>(comment.id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    comments
        .call_action::<MarkAsSpam>(spam.id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    comments
        .call_action::<Approve>(elsewhere.id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Approved);
    assert_eq!(Comment::find_or_fail(spam.id).await?.status, CommentStatus::Spam);
    assert_eq!(
        Comment::find_or_fail(elsewhere.id).await?.status,
        CommentStatus::Pending
    );

    // The comments belong to the posts, so the page files none.
    comments
        .store(
            FormData::new()
                .set(Comment::author_name, "Reader")
                .set(Comment::body, "A fair take."),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    assert_eq!(
        Comment::query()
            .filter(Comment::author_name.eq("Reader"))
            .count()
            .await?,
        0
    );
    Ok(())
}

#[laravel::test]
async fn a_contributor_reads_no_sections_comments(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let section = create!(Category::factory() { name: "Opinion pieces", slug: "opinion-pieces" })
        .recycle(&forge)
        .await?;
    app.get(format!("/admin/forge/categories/{}/comments", section.slug))
        .acting_as_past_challenge(&staff(Role::Contributor).await?)
        .await
        .assert_forbidden();
    Ok(())
}
