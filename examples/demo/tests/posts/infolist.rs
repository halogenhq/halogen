//! A post's View page: its infolist rather than the form, the lazy Activity section with the
//! comments it repeats, and the licensed cover that shows by a signed URL.

use app::admin::resources::PostResource;
use app::models::{Comment, Post, Stage, Tag, User};
use halogen::action::EditAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn the_view_page_shows_the_infolist_rather_than_the_form(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let post = create!(Post::factory() {
        user: &editor,
        title: "Hello",
        content: Some("<p>One <em>two</em> three</p>"),
        canonical_url: Some("https://example.com/hello"),
    })
    .await?;

    let view = app
        .halogen()
        .show::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen();
    view.component("Halogen/Resources/View")
        .equals("resource.infolist.components.0.name", "title")
        .equals("resource.infolist.components.11.lazy", "activity")
        .equals("record.id", post.id)
        .assert_infolist_entry_state("title", "Hello")
        .assert_infolist_entry_exists("word_count")
        .equals("entryUrls.canonical_url", "https://example.com/hello")
        .assert_header_action_visible::<EditAction>()
        // The record holds the infolist's entries alone: no form field, version or option label.
        .missing("record.content")
        .missing("record.version")
        .missing("optionLabels")
        // A lazy section's entries wait until it shows.
        .missing("lazyEntries.activity")
        .missing("record.word_count");

    let activity = view.reload_only(&["lazyEntries.activity"]).await;
    activity
        .equals("lazyEntries.activity.values.word_count", 3)
        .has("lazyEntries.activity.values.created_at")
        .has("lazyEntries.activity.values.updated_at")
        .equals("lazyEntries.activity.urls", json!({}));

    // The edit page still shows the form, with its version.
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .has("record.version")
        .has("optionLabels")
        .equals("entryUrls", json!({}));
    Ok(())
}

#[laravel::test]
async fn an_entry_links_only_to_an_allowed_scheme(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let post = create!(Post::factory() {
        user: &editor,
        canonical_url: Some("javascript:alert(1)"),
    })
    .await?;

    app.halogen()
        .show::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .equals("record.canonical_url", "javascript:alert(1)")
        .equals("entryUrls", json!({}));
    Ok(())
}

#[laravel::test]
async fn the_view_page_shows_the_author_stage_dates_and_tags(app: Application) -> laravel::Result<()> {
    let editor = create!(User::factory() { name: "Ann Editor" }).await?;
    let post = create!(Post::factory() {
        user: &editor,
        title: "Hello",
        stage: Stage::Ready,
        published: true,
        published_at: Some(laravel::now()),
        reading_time: Some(4),
    })
    .await?;
    let rust = create!(Tag {
        name: "Rust",
        handle: "rust"
    })
    .await?;
    post.tags().attach([&rust]).await?;

    let view = app
        .halogen()
        .show::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen();
    view.component("Halogen/Resources/View")
        .equals("resource.infolist.components.1.component", "TextEntry")
        .equals("resource.infolist.components.1.name", "user__name")
        .equals("resource.infolist.components.1.label", "Author")
        .equals("resource.infolist.components.2.badge", true)
        .equals(
            "resource.infolist.components.2.labels.2",
            json!({ "value": "in_review", "label": "In review" }),
        )
        .equals("resource.infolist.components.3.name", "tags__handle")
        .equals("resource.infolist.components.3.prefix", "#")
        .equals("resource.infolist.components.4.component", "IconEntry")
        .equals("resource.infolist.components.10.children.0.format", "dateTime")
        .equals("resource.infolist.components.10.children.1.format", "date")
        .equals("record.user__name", "Ann Editor")
        .equals("record.stage", "ready")
        .equals("record.tags__handle", json!(["rust"]))
        .equals("record.published", true)
        .equals("record.reading_time", 4)
        .has("record.published_at")
        // The View page shows entries, not fields: none of its components takes input.
        .missing("resource.infolist.components.0.required")
        .missing("record.user")
        .equals("record.cover", json!(null));
    let components = view
        .prop("resource.infolist.components")
        .expect("the infolist's components");
    let mut names = Vec::new();
    collect_components(components, &mut names);
    assert!(
        names.iter().all(|name| name.ends_with("Entry") || name == "Section"),
        "{names:?}"
    );
    Ok(())
}

/// The component names of `components` and of the layouts and entries inside them.
fn collect_components(components: &Value, names: &mut Vec<String>) {
    for component in components.as_array().into_iter().flatten() {
        names.push(component["component"].as_str().unwrap_or_default().to_owned());
        collect_components(&component["children"], names);
    }
}

#[laravel::test]
async fn a_lazy_section_loads_the_comments_it_repeats(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let post = create!(Post::factory() { user: &editor }).await?;
    create!(Comment::factory() { post: &post, body: "First!" }).await?;
    create!(Comment::factory() { post: &post, body: "Second" }).await?;

    let view = app
        .halogen()
        .show::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen();
    view.equals(
        "resource.infolist.components.11.children.3.component",
        "RepeatableEntry",
    )
    .equals("resource.infolist.components.11.children.3.name", "comments")
    .equals("resource.infolist.components.11.children.3.children.0.name", "body")
    .missing("record.comments");
    view.reload_only(&["lazyEntries.activity"])
        .await
        .equals("lazyEntries.activity.values.comments.0.values.body", "First!")
        .equals("lazyEntries.activity.values.comments.1.values.body", "Second")
        .has("lazyEntries.activity.values.comments.0.values.created_at")
        .missing("lazyEntries.activity.values.comments.0.values.post_id")
        .missing("lazyEntries.activity.values.comments.0.values.author_email");
    Ok(())
}

#[laravel::test]
async fn a_licensed_cover_shows_by_a_signed_url(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let editor = User::factory().create().await?;
    local.put("covers/view.png", "pixels").await?;
    let post = create!(Post::factory() { user: &editor, cover: "covers/view.png", cover_licensed: true }).await?;

    let view = app
        .halogen()
        .show::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen();
    view.equals("resource.infolist.components.7.component", "ImageEntry")
        .equals("resource.infolist.components.7.alt", "Cover");
    let url = view
        .prop("record.cover")
        .and_then(|url| url.as_str().map(str::to_owned))
        .expect("the cover's URL");
    assert!(url.contains("signature="), "{url}");
    app.get(&url).await.assert_ok();
    Ok(())
}
