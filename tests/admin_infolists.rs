//! The View page's infolist, its lazy sections, and the entries that a page hides (P33).

use app::admin::resources::{PostResource, UserResource};
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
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
        .equals("resource.infolist.components.5.lazy", "activity")
        .equals("record.id", post.id)
        .equals("record.title", "Hello")
        .equals("record.body", "One two three")
        .equals("entryUrls.canonical_url", "https://example.com/hello")
        .equals("headerActions.0.name", "edit")
        // The record holds the infolist's entries alone: no form field, version or option label.
        .missing("record.reading_time")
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
