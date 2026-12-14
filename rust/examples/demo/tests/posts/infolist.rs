//! A post's View page: its infolist rather than the form, the article that the server sanitizes, the
//! fee section that only admins receive, Publish in the publishing section's header, the actions
//! that follow the author and the canonical URL, the lazy section of its dates, words and comments,
//! and the licensed cover that shows by a signed URL.

use app::admin::actions::{ChangeAuthor, Publish};
use app::admin::resources::PostResource;
use app::models::{Comment, Post, Role, User};
use halogen::action::{ActionName, EditAction};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{ActingAsStaff, forge};

#[laravel::test]
async fn the_view_page_shows_the_infolist_rather_than_the_form(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() {
        user: &editor,
        title: "Hello",
        content: Some("<p>One <em>two</em> three</p>"),
        canonical_url: Some("https://example.com/hello"),
    })
    .recycle(&forge)
    .await?;

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    view.component("Halogen/Resources/View")
        .equals("resource.infolist.components.0.name", "title")
        .equals("resource.infolist.components.13.lazy", "dates-words-and-comments")
        .equals("record.id", post.id)
        .assert_infolist_entry_state("title", "Hello")
        .assert_infolist_entry_state("content", "<p>One <em>two</em> three</p>")
        .assert_infolist_entry_exists("word_count")
        .assert_header_action_visible::<EditAction>()
        // The record holds the infolist's entries alone: no form field, version or option label.
        .missing("record.user_id")
        .missing("record.version")
        .missing("optionLabels")
        // A lazy section's entries wait until it shows.
        .missing("lazyEntries.dates-words-and-comments")
        .missing("record.word_count");

    // The visibility's icon names itself, on hover and to a screen reader.
    let components = view.prop("resource.infolist.components").expect("the entries").clone();
    let visibility = components
        .as_array()
        .and_then(|components| components.iter().find(|entry| entry["name"] == "visibility"))
        .expect("the visibility entry");
    assert_eq!(visibility["iconOnly"], true);
    assert!(
        visibility["labels"]
            .as_array()
            .is_some_and(|labels| labels.iter().any(|label| label["label"] == "Private"))
    );

    let activity = view.reload_only(&["lazyEntries.dates-words-and-comments"]).await;
    activity
        .equals("lazyEntries.dates-words-and-comments.values.word_count", 3)
        .has("lazyEntries.dates-words-and-comments.values.created_at")
        .has("lazyEntries.dates-words-and-comments.values.updated_at")
        .equals("lazyEntries.dates-words-and-comments.urls", json!({}));

    // The edit page still shows the form, with its version.
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .has("record.version")
        .has("optionLabels")
        .equals("entryUrls", json!({}));
    Ok(())
}

#[laravel::test]
async fn a_lazy_section_loads_the_comments_it_repeats(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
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
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    view.equals(
        "resource.infolist.components.13.children.3.component",
        "RepeatableEntry",
    )
    .equals("resource.infolist.components.13.children.3.name", "comments")
    .equals("resource.infolist.components.13.children.3.children.0.name", "body")
    .missing("record.comments");
    view.reload_only(&["lazyEntries.dates-words-and-comments"])
        .await
        .equals(
            "lazyEntries.dates-words-and-comments.values.comments.0.values.body",
            "First!",
        )
        .equals(
            "lazyEntries.dates-words-and-comments.values.comments.1.values.body",
            "Second",
        )
        .has("lazyEntries.dates-words-and-comments.values.comments.0.values.created_at")
        .missing("lazyEntries.dates-words-and-comments.values.comments.0.values.post_id")
        .missing("lazyEntries.dates-words-and-comments.values.comments.0.values.author_email");
    Ok(())
}

#[laravel::test]
async fn a_licensed_cover_shows_by_a_signed_url(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    local.put("covers/view.png", "pixels").await?;
    let post = create!(Post::factory() { user: &editor, cover: "covers/view.png", cover_licensed: true })
        .recycle(&forge)
        .await?;

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    view.equals("resource.infolist.components.8.component", "ImageEntry")
        .equals("resource.infolist.components.8.alt", "Cover");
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
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &editor, cover: "covers/cleaned-up.png", cover_licensed: true })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("resource.infolist.components.8.placeholder", "No cover")
        .equals("record.cover", json!(null));
    Ok(())
}

#[laravel::test]
async fn an_article_shows_its_markup_but_never_runs_a_script(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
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
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    view.equals("resource.infolist.components.7.name", "content")
        .equals("resource.infolist.components.7.html", true);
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
    let editor = User::factory().has(User::publications, &forge).create().await?;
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
        .acting_as_staff(&editor)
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
async fn only_an_admin_receives_a_posts_fee(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let writer = User::factory()
        .has(User::publications, &forge)
        .role(Role::Author)
        .create()
        .await?;
    let post = create!(Post::factory() { user: &writer, fee: Some(1_500_000) })
        .recycle(&forge)
        .await?;
    let admin = User::factory()
        .has(User::publications, &forge)
        .role(Role::Admin)
        .create()
        .await?;
    let editor = User::factory()
        .has(User::publications, &forge)
        .role(Role::Editor)
        .create()
        .await?;

    app.halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen()
        .equals("resource.infolist.components.12.heading", "Fee")
        .equals("resource.infolist.components.12.children.0.name", "fee")
        .equals("resource.infolist.components.12.children.0.numeric.currency", "VND")
        .equals("resource.infolist.components.12.children.0.numeric.locale", "vi-VN")
        .assert_infolist_entry_state("fee", 1_500_000);

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    // Neither the section, its entry nor the value reaches the editor, whose infolist goes on with
    // Publishing.
    view.missing("record.fee")
        .assert_infolist_entry_hidden("fee")
        .equals("resource.infolist.components.12.component", "Section")
        .equals("resource.infolist.components.12.heading", "Publishing");
    let infolist = view.prop("resource.infolist.components").expect("the infolist");
    let mut headings = Vec::new();
    collect_headings(infolist, &mut headings);
    assert!(!headings.contains(&"Fee".to_owned()), "{headings:?}");
    Ok(())
}

/// The headings of the sections in `components` and in the layouts inside them.
fn collect_headings(components: &Value, headings: &mut Vec<String>) {
    for component in components.as_array().into_iter().flatten() {
        if let Some(heading) = component["heading"].as_str() {
            headings.push(heading.to_owned());
        }
        collect_headings(&component["children"], headings);
    }
}

#[laravel::test]
async fn the_actions_beside_the_entries_and_in_the_publishing_header_show_as_the_post_offers_them(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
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
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    view.equals(
        "resource.infolist.components.11.suffixAction.action.name",
        "open-original",
    )
    .equals(
        "resource.infolist.components.11.suffixAction.state.url",
        "https://example.com/original",
    )
    .equals(
        "resource.infolist.components.1.suffixAction.action.name",
        ChangeAuthor::NAME,
    )
    .equals("resource.infolist.components.12.heading", "Publishing")
    .equals(
        "resource.infolist.components.12.headerActions.0.action.name",
        Publish::NAME,
    )
    .equals("resource.infolist.components.12.headerActions.0.state.version", 0)
    .missing("resource.infolist.components.12.children.0.suffixAction");

    // A published post offers no Publish, and a URL it may not open offers no original.
    let published = create!(Post::factory() {
        user: &editor,
        published: true,
        published_at: Some(laravel::now()),
        canonical_url: Some("javascript:alert(1)"),
    })
    .recycle(&forge)
    .await?;
    app.halogen()
        .tenant(&forge)
        .show::<PostResource>(published.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .has("resource.infolist.components.11.suffixAction.action")
        .missing("resource.infolist.components.11.suffixAction.state")
        .has("resource.infolist.components.12.headerActions.0.action")
        .missing("resource.infolist.components.12.headerActions.0.state");
    Ok(())
}
