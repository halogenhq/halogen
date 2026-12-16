//! The comment form: the post it starts on, the posts' table that it picks one from, and the screenshots the reader's Markdown attaches on the
//! public disk.

use app::admin::resources::CommentResource;
use app::models::{Comment, Post, Role, Stage, User};
use halogen::table::SortDirection;
use halogen::testing::prelude::*;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

use crate::support::{draft, forge, staff};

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
    let page = app.get(&url).acting_as_past_challenge(&moderator).await;
    let page = page.assert_halogen().resource::<CommentResource>();
    assert_eq!(page.form_field(Comment::post_id)["default"], json!(post.id));
    page.equals("optionLabels.post_id", "Ownership in practice");
    Ok(())
}

#[laravel::test]
async fn a_moderator_picks_a_comments_post_from_the_posts_own_table(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let writer = staff(Role::Author).await?;
    let ownership = draft(&writer, "Ownership in practice").await?;
    let mut lifetimes = draft(&writer, "Lifetimes in practice").await?;
    let panel = app.halogen::<User>().tenant(&forge);

    let page = panel
        .create::<CommentResource>()
        .acting_as_past_challenge(&moderator)
        .await;
    let page = page.assert_halogen().resource::<CommentResource>();
    assert_eq!(page.form_field(Comment::post_id)["tableSelect"], json!(true));

    // The table is the posts' own, without what it does beside finding one.
    let table = panel
        .clone()
        .sort(Post::title, SortDirection::Asc)
        .select_table::<CommentResource>(Comment::post_id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_select_table();
    assert_eq!(table.resource.slug, "posts");
    let shown = &table.resource.table;
    assert!(shown.record_actions.is_empty() && shown.toolbar_actions.is_empty() && shown.groups.is_empty());
    let offered: Vec<(String, &str)> = table
        .options
        .iter()
        .map(|option| (option.value.clone(), option.label.as_str()))
        .collect();
    assert_eq!(
        offered,
        [
            (lifetimes.id.to_string(), "Lifetimes in practice"),
            (ownership.id.to_string(), "Ownership in practice"),
        ]
    );

    // Its filters narrow what it offers.
    lifetimes.update().stage(Stage::Ready).await?;
    let table = panel
        .clone()
        .filter(Post::stage, [Stage::Ready])
        .select_table::<CommentResource>(Comment::post_id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_select_table();
    assert_eq!(table.options.len(), 1);
    assert_eq!(table.options[0].value, lifetimes.id.to_string());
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
        .halogen()
        .tenant(&forge)
        .upload::<CommentResource>(Comment::body, Attachment::fake_image("error.png", 64, 48))
        .acting_as_past_challenge(&moderator)
        .await;
    let token = upload.assert_upload_token();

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
        .acting_as_past_challenge(&moderator)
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
            .acting_as_past_challenge(&moderator)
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
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    public.assert_missing(path).await;
    public.assert_exists("comments/other.png").await;
    Ok(())
}
