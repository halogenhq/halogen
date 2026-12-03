//! The View page's infolist, its lazy sections, and the entries that a page hides (P33).

use app::admin::resources::{PostResource, UserResource};
use app::models::{Comment, Post, Tag, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_view_page_shows_the_infolist_rather_than_the_form(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let post = create!(Post::factory() {
        user: &editor,
        title: "Hello",
        body: Some("One two three"),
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
        .equals("resource.infolist.components.9.lazy", "activity")
        .equals("record.id", post.id)
        .equals("record.title", "Hello")
        .equals("record.body", "One two three")
        .equals("entryUrls.canonical_url", "https://example.com/hello")
        .equals("headerActions.0.name", "edit")
        // The record holds the infolist's entries alone: no form field, version or option label.
        .missing("record.visibility")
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
async fn a_page_that_hides_an_entry_receives_no_value_of_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let user = User::factory().create().await?;

    app.halogen()
        .edit::<UserResource>(user.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .has("record.email")
        .missing("record.email_verified_at");
    app.halogen()
        .show::<UserResource>(user.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .component("Halogen/Resources/View")
        .has("record.email")
        .has("record.email_verified_at");
    Ok(())
}

#[laravel::test]
async fn the_view_page_shows_the_author_status_dates_and_tags(app: Application) -> laravel::Result<()> {
    let editor = create!(User::factory() { name: "Ann Editor" }).await?;
    let post = create!(Post::factory() {
        user: &editor,
        title: "Hello",
        status: "review",
        published: true,
        published_at: Some(laravel::now()),
        reading_time: Some(4),
    })
    .await?;
    let rust = Tag::create().name("Rust").await?;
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
            "resource.infolist.components.2.labels.1",
            json!({ "value": "review", "label": "In review" }),
        )
        .equals("resource.infolist.components.3.name", "tags__name")
        .equals("resource.infolist.components.4.component", "IconEntry")
        .equals("resource.infolist.components.8.children.0.format", "dateTime")
        .equals("resource.infolist.components.8.children.1.format", "date")
        .equals("record.user__name", "Ann Editor")
        .equals("record.status", "review")
        .equals("record.tags__name", json!(["Rust"]))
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
        names
            .iter()
            .all(|name| name.ends_with("Entry") || ["Section"].contains(&name.as_str())),
        "{names:?}"
    );
    Ok(())
}

/// The component names of `components` and of the layouts and entries inside them.
fn collect_components(components: &serde_json::Value, names: &mut Vec<String>) {
    for component in components.as_array().into_iter().flatten() {
        names.push(component["component"].as_str().unwrap_or_default().to_owned());
        collect_components(&component["children"], names);
    }
}

#[laravel::test]
async fn a_lazy_section_loads_the_comments_it_repeats(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let post = create!(Post::factory() { user: &editor }).await?;
    Comment::create().post_id(post.id).body("First!").await?;
    Comment::create().post_id(post.id).body("Second").await?;

    let view = app
        .halogen()
        .show::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen();
    view.equals("resource.infolist.components.9.children.3.component", "RepeatableEntry")
        .equals("resource.infolist.components.9.children.3.name", "comments")
        .equals("resource.infolist.components.9.children.3.children.0.name", "body")
        .missing("record.comments");
    view.reload_only(&["lazyEntries.activity"])
        .await
        .equals("lazyEntries.activity.values.comments.0.values.body", "First!")
        .equals("lazyEntries.activity.values.comments.1.values.body", "Second")
        .has("lazyEntries.activity.values.comments.0.values.created_at")
        .missing("lazyEntries.activity.values.comments.0.values.post_id");
    Ok(())
}

#[laravel::test]
async fn a_private_cover_shows_by_a_signed_url(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let editor = User::factory().create().await?;
    local.put("covers/view.png", "pixels").await?;
    let post = create!(Post::factory() { user: &editor, cover: "covers/view.png" }).await?;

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
