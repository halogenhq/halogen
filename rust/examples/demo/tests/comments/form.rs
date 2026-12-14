//! The comment form: the reader's Markdown, stored as written, with the screenshots it attaches on
//! the public disk, and the address the website received it from, which moderators read but don't
//! change.

use app::admin::resources::CommentResource;
use app::models::{Comment, Role, User};
use halogen::testing::prelude::*;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

use crate::support::ActingAsStaff;
use crate::support::{draft, forge, staff};

#[laravel::test]
async fn markdown_is_stored_as_written_since_it_is_sanitized_when_rendered(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let body = "Try this:\n\n```rust\nfn main() {}\n```\n\n<b onclick=\"steal()\">Thanks</b>";

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<CommentResource>()
        .acting_as_staff(&moderator)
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
            ["attachFiles"],
            ["undo", "redo"],
        ])
    );
    assert_eq!(
        field["fileAttachmentsAcceptedFileTypes"],
        json!(["image/png", "image/jpeg", "image/gif", "image/webp"])
    );
    assert_eq!(field["maxHeight"], "32rem");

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
        .tenant(&forge)
        .store_raw::<CommentResource>(input(body.to_owned()))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let saved = Comment::first_where(Comment::author_name.eq("Ada"))
        .await?
        .expect("created");
    assert_eq!(saved.body, body);

    app.halogen()
        .tenant(&forge)
        .update_raw::<CommentResource>(saved.id, input("x".repeat(10_001)))
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["body"]);
    Ok(())
}

#[laravel::test]
async fn the_ip_address_is_read_and_the_email_checked(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = create!(Comment::factory() { post: &post, ip_address: "203.0.113.7" })
        .recycle(&forge)
        .await?;

    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<CommentResource>(comment.id)
        .acting_as_staff(&moderator)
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
        .tenant(&forge)
        .update_raw::<CommentResource>(comment.id, input("not-an-email"))
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["author_email"]);
    app.halogen()
        .tenant(&forge)
        .update_raw::<CommentResource>(comment.id, input("ada@example.com"))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_to(format!("/admin/forge/comments/{}/edit", comment.id));
    let saved = Comment::find_or_fail(comment.id).await?;
    assert_eq!(saved.author_email, "ada@example.com");
    assert_eq!(saved.ip_address.as_deref(), Some("203.0.113.7"));
    Ok(())
}

#[laravel::test]
async fn a_comment_added_from_a_post_starts_on_that_post(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Ownership in practice").await?;

    let url = app
        .halogen::<User>()
        .tenant(&forge().await?)
        .scope(async || CommentResource::create_url_with(|data| data.insert(Comment::post_id, post.id)))
        .await?;
    assert!(
        url.ends_with(&format!("/admin/forge/comments/create?fill%5Bpost_id%5D={}", post.id)),
        "{url}"
    );
    let page = app.get(&url).acting_as_staff(&moderator).await;
    let page = page.assert_halogen();
    assert_eq!(page.form_field("post_id")["default"], json!(post.id));
    page.equals("optionLabels.post_id", "Ownership in practice");
    Ok(())
}

#[laravel::test]
async fn a_screenshot_is_attached_on_the_public_disk_and_no_other_image_on_the_disk_is_taken(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    public.put("comments/other.png", "png").await?;

    let upload = app
        .post("/admin/forge/uploads")
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .form([("resource", "comments"), ("field", "body")])
        .attach("file", Attachment::fake_image("error.png", 64, 48))
        .await;
    upload.assert_ok();
    let token = upload.json()["token"].as_str().expect("the upload's token").to_owned();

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
        .tenant(&forge)
        .store_raw::<CommentResource>(input(format!(
            "It fails here:\n\n![error.png]({token})\n\n![their logo](https://example.com/logo.png)"
        )))
        .acting_as_staff(&moderator)
        .with_cookies_from(&upload)
        .await
        .assert_redirect_contains("/edit");
    let saved = Comment::first_where(Comment::author_name.eq("Ada"))
        .await?
        .expect("created");

    // The screenshot is stored on the public disk, where the website shows it from its URL, and the
    // image that the comment links elsewhere stays as written.
    let url = saved
        .body
        .split("![error.png](")
        .nth(1)
        .and_then(|rest| rest.split(')').next())
        .expect("the screenshot's URL")
        .to_owned();
    let path = &url[url.find("comments/").expect("in the comments directory")..];
    public.assert_exists(path).await;
    assert!(
        saved.body.ends_with("![their logo](https://example.com/logo.png)"),
        "{}",
        saved.body
    );

    // An image on the disk that the comment doesn't hold, such as another comment's, or a forged token is
    // refused, and the comment keeps its own.
    let base = &url[..url.len() - path.len()];
    for foreign in [format!("{base}comments/other.png"), format!("{}x", token)] {
        app.halogen()
            .tenant(&forge)
            .update_raw::<CommentResource>(saved.id, input(format!("![error.png]({url}) ![x]({foreign})")))
            .acting_as_staff(&moderator)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid(&["body"]);
    }
    assert_eq!(Comment::find_or_fail(saved.id).await?.body, saved.body);

    // An image the text no longer holds leaves the disk once the save commits.
    app.halogen()
        .tenant(&forge)
        .update_raw::<CommentResource>(saved.id, input("Fixed it myself.".to_owned()))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();
    public.assert_missing(path).await;
    public.assert_exists("comments/other.png").await;
    Ok(())
}
