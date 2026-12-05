//! The comment form: the reader's Markdown, stored as written, and the address the website received
//! it from, which moderators read but don't change.

use app::admin::resources::CommentResource;
use app::models::{Comment, Role};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{draft, staff};

#[laravel::test]
async fn markdown_is_stored_as_written_since_it_is_sanitized_when_rendered(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let body = "Try this:\n\n```rust\nfn main() {}\n```\n\n<b onclick=\"steal()\">Thanks</b>";

    let create = app
        .halogen()
        .create::<CommentResource>()
        .acting_as(&moderator)
        .await
        .assert_halogen();
    let field = create.form_field("body");
    assert_eq!(field["component"], "MarkdownEditor");
    assert_eq!(field["maxLength"], 10_000);
    assert_eq!(
        field["toolbarButtons"],
        json!([
            ["bold", "italic", "link"],
            ["blockquote", "codeBlock", "bulletList", "orderedList"],
            ["undo", "redo"],
        ])
    );

    let input = |body: String| {
        json!({
            "post_id": post.id,
            "author_name": "Ada",
            "author_email": "ada@example.com",
            "body": body,
            "status": "pending",
        })
    };
    app.halogen()
        .store_raw::<CommentResource>(input(body.to_owned()))
        .acting_as(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let saved = Comment::first_where(Comment::author_name.eq("Ada"))
        .await?
        .expect("created");
    assert_eq!(saved.body, body);

    app.halogen()
        .update_raw::<CommentResource>(saved.id, input("x".repeat(10_001)))
        .acting_as(&moderator)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["body"]);
    Ok(())
}

#[laravel::test]
async fn the_ip_address_is_read_and_the_email_checked(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = create!(Comment::factory() { post: &post, ip_address: "203.0.113.7" }).await?;

    let edit = app
        .halogen()
        .edit::<CommentResource>(comment.id)
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .assert_form_field_read_only("ip_address")
        .equals("record.ip_address", "203.0.113.7")
        .clone();
    assert_eq!(edit.form_field("ip_address")["label"], "IP address");
    assert_eq!(edit.form_field("author_email")["type"], "email");

    let input = |email: &str| {
        json!({
            "post_id": post.id,
            "author_name": comment.author_name,
            "author_email": email,
            "body": comment.body,
            "status": "approved",
            "ip_address": "198.51.100.1",
        })
    };
    app.halogen()
        .update_raw::<CommentResource>(comment.id, input("not-an-email"))
        .acting_as(&moderator)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["author_email"]);
    app.halogen()
        .update_raw::<CommentResource>(comment.id, input("ada@example.com"))
        .acting_as(&moderator)
        .await
        .assert_redirect_to(format!("/admin/comments/{}/edit", comment.id));
    let saved = Comment::find_or_fail(comment.id).await?;
    assert_eq!(saved.author_email, "ada@example.com");
    assert_eq!(saved.ip_address.as_deref(), Some("203.0.113.7"));
    Ok(())
}

#[laravel::test]
async fn a_comment_added_from_a_post_starts_on_that_post(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Ownership in practice").await?;

    let url = CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id))?;
    assert!(
        url.ends_with(&format!("/admin/comments/create?fill%5Bpost_id%5D={}", post.id)),
        "{url}"
    );
    let page = app.get(&url).acting_as(&moderator).await;
    let page = page.assert_halogen();
    assert_eq!(page.form_field("post_id")["default"], json!(post.id));
    page.equals("optionLabels.post_id", "Ownership in practice");
    Ok(())
}
