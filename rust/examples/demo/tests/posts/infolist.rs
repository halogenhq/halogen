//! A post's View page: the article that the server sanitizes, the actions that follow the author and the
//! canonical URL, the lazy section of its comments, and the licensed cover that shows by a signed URL.

use app::admin::actions::ChangeAuthor;
use app::admin::resources::PostResource;
use app::models::{Comment, Post, Role};
use halogen::action::ActionName;
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{forge, staff};

/// The infolist's component whose `key` is `value`, wherever its layouts put it.
fn component<R>(page: &AssertableHalogenPage<R>, key: &str, value: &str) -> Value {
    fn find(components: &Value, key: &str, value: &str) -> Option<Value> {
        components.as_array()?.iter().find_map(|component| {
            if component[key] == value {
                return Some(component.clone());
            }
            find(&component["children"], key, value)
        })
    }
    let components = page.prop("resource.infolist.components").expect("the infolist");
    find(components, key, value).unwrap_or_else(|| panic!("no component has the {key} {value}"))
}

#[laravel::test]
async fn a_lazy_section_loads_the_comments_it_repeats(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    create!(Comment::factory() { post: &post, body: "First!" })
        .recycle(&forge)
        .await?;
    create!(Comment::factory() { post: &post, body: "Second" })
        .recycle(&forge)
        .await?;

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let comments = component(&view, "name", "comments");
    assert_eq!(comments["component"], "RepeatableEntry");
    assert_eq!(comments["children"][0]["name"], "body");
    view.missing("record.comments");
    view.reload_only(&["lazyEntries.comments"])
        .await
        .equals("lazyEntries.comments.values.comments.0.values.body", "First!")
        .equals("lazyEntries.comments.values.comments.1.values.body", "Second")
        .has("lazyEntries.comments.values.comments.0.values.created_at")
        .missing("lazyEntries.comments.values.comments.0.values.post_id")
        .missing("lazyEntries.comments.values.comments.0.values.author_email");
    Ok(())
}

#[laravel::test]
async fn a_licensed_cover_shows_by_a_signed_url(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let editor = staff(Role::Editor).await?;
    local.put("covers/view.png", "pixels").await?;
    let post = create!(Post::factory() { user: &editor, cover: "covers/view.png", cover_licensed: true })
        .recycle(&forge)
        .await?;

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let cover = component(&view, "name", "cover");
    assert_eq!(
        (&cover["component"], &cover["alt"]),
        (&json!("ImageEntry"), &json!("Cover"))
    );
    let url = view
        .prop("record.cover")
        .and_then(|url| url.as_str().map(str::to_owned))
        .expect("the cover's URL");
    assert!(url.contains("signature="), "{url}");
    app.get(&url).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn a_cover_whose_file_is_gone_shows_as_no_cover(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    storage::fake("local")?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor, cover: "covers/cleaned-up.png", cover_licensed: true })
        .recycle(&forge)
        .await?;

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    view.equals("record.cover", json!(null));
    assert_eq!(component(&view, "name", "cover")["placeholder"], "No cover");
    Ok(())
}

#[laravel::test]
async fn an_article_shows_its_markup_but_never_runs_a_script(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() {
        user: &editor,
        content: Some("<p>Read <strong>this</strong></p><script>alert(1)</script><img src=\"x\" onerror=\"alert(2)\">"),
    })
    .recycle(&forge)
    .await?;

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    assert_eq!(component(&view, "name", "content")["html"], true);
    let article = view
        .prop("record.content")
        .and_then(Value::as_str)
        .expect("the article")
        .to_owned();
    assert!(article.contains("<strong>this</strong>"), "{article}");
    assert!(
        !article.contains("<script") && !article.contains("onerror") && !article.contains("alert"),
        "{article}"
    );
    Ok(())
}

#[laravel::test]
async fn an_articles_private_images_show_by_signed_urls(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let editor = staff(Role::Editor).await?;
    local.put("attachments/diagram.png", "pixels").await?;
    let post = create!(Post::factory() {
        user: &editor,
        content: Some("<p>The pipeline:</p><img data-id=\"attachments/diagram.png\" alt=\"Diagram\">"),
    })
    .recycle(&forge)
    .await?;

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let article = view
        .prop("record.content")
        .and_then(Value::as_str)
        .expect("the article")
        .to_owned();
    assert!(article.contains(r#"data-id="attachments/diagram.png""#), "{article}");
    assert!(article.contains("signature="), "{article}");
    Ok(())
}

#[laravel::test]
async fn the_actions_beside_the_entries_show_as_the_post_offers_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let draft = create!(Post::factory() {
        user: &editor,
        published: false,
        canonical_url: Some("https://example.com/original"),
    })
    .recycle(&forge)
    .await?;

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(draft.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let original = &component(&view, "name", "canonical_url")["suffixAction"];
    assert_eq!(original["action"]["name"], "open-original");
    assert_eq!(original["state"]["url"], "https://example.com/original");
    let author = &component(&view, "label", "Author")["suffixAction"];
    assert_eq!(author["action"]["name"], ChangeAuthor::NAME);

    // A URL that the post may not open offers no original.
    let published = create!(Post::factory() {
        user: &editor,
        published: true,
        published_at: Some(laravel::now()),
        canonical_url: Some("javascript:alert(1)"),
    })
    .recycle(&forge)
    .await?;
    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(published.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    assert!(component(&view, "name", "canonical_url")["suffixAction"].is_null());
    Ok(())
}
