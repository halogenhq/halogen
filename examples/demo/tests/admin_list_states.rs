//! The list's filter features and states: a relationship filter that searches its options, multiple
//! values, tabs with their counts, and an empty state (T25.2, T25.4).

use app::admin::resources::{AnnouncementResource, CommentResource, PostResource};
use app::models::{Announcement, Comment, Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_searchable_relationship_filter_searches_the_related_records(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rust = create!(Post::factory() { user: &user, title: "Rust news" }).await?;
    let go = create!(Post::factory() { user: &user, title: "Go news" }).await?;
    Comment::create().post_id(rust.id).body("On Rust").await?;

    // The page carries no options: the filter loads them as the user types.
    app.halogen()
        .index::<CommentResource>()
        .acting_as(&user)
        .await
        .assert_halogen()
        .equals("resource.table.filters.0.name", "post_id")
        .equals("resource.table.filters.0.searchable", true)
        .equals(
            "resource.table.filters.0.relationship",
            json!({ "name": "post_id", "titleAttribute": "title" }),
        )
        .missing("resource.table.filters.0.options");

    let found = app
        .halogen()
        .search("Rust")
        .filter_options::<CommentResource>("post_id")
        .acting_as(&user)
        .await
        .assert_ok()
        .json();
    assert_eq!(found, json!([{ "value": rust.id.to_string(), "label": "Rust news" }]));

    let first = app
        .halogen()
        .filter_options::<CommentResource>("post_id")
        .acting_as(&user)
        .await
        .json();
    assert_eq!(
        first,
        json!([
            { "value": go.id.to_string(), "label": "Go news" },
            { "value": rust.id.to_string(), "label": "Rust news" },
        ])
    );

    // The chips label the chosen posts by key.
    let chosen = app
        .halogen()
        .query([("values[]", go.id.to_string()), ("values[]", "0".to_owned())])
        .filter_options::<CommentResource>("post_id")
        .acting_as(&user)
        .await
        .json();
    assert_eq!(chosen, json!([{ "value": go.id.to_string(), "label": "Go news" }]));

    app.halogen()
        .filter("post_id", go.id)
        .index::<CommentResource>()
        .acting_as(&user)
        .await
        .assert_halogen()
        .assert_count_table_records(0);
    Ok(())
}

#[laravel::test]
async fn a_filter_without_options_or_another_users_scope_isnt_searched(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let author = create!(User::factory() { email: "ann@author.test" }).await?;
    create!(Post::factory() { user: &user, title: "Not Ann's" }).await?;
    let own = create!(Post::factory() { user: &author, title: "Ann's" }).await?;

    for filter in ["unknown", "mine", "published"] {
        app.halogen()
            .filter_options::<PostResource>(filter)
            .acting_as(&user)
            .await
            .assert_not_found();
    }

    // An author's options keep to the posts the author may see.
    let found = app
        .halogen()
        .filter_options::<CommentResource>("post_id")
        .acting_as(&author)
        .await
        .json();
    assert_eq!(found, json!([{ "value": own.id.to_string(), "label": "Ann's" }]));
    Ok(())
}

#[laravel::test]
async fn a_multiple_filter_keeps_the_records_of_each_chosen_value(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &admin, status: "draft" }).await?;
    let review = create!(Post::factory() { user: &admin, status: "review" }).await?;
    let published = create!(Post::factory() { user: &admin, status: "published" }).await?;

    app.halogen()
        .query([("filter[status][]", "draft"), ("filter[status][]", "review")])
        .index::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("resource.table.filters.3.multiple", true)
        .equals("resource.table.filtersLayout", "aboveContent")
        .equals("query.filters.status", json!(["draft", "review"]))
        .assert_can_see_table_records([draft.id, review.id])
        .assert_can_not_see_table_records([published.id]);
    Ok(())
}

#[laravel::test]
async fn tabs_keep_their_records_and_count_them(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pinned = Announcement::create().title("Pinned").pinned(true).await?;
    let plain = Announcement::create().title("Plain").await?;

    let page = app
        .halogen()
        .index::<AnnouncementResource>()
        .acting_as(&user)
        .await
        .assert_halogen()
        .equals(
            "resource.table.tabs",
            json!([
                { "name": "all", "label": "All" },
                { "name": "pinned", "label": "Pinned", "icon": "pin", "badgeCount": true },
            ]),
        )
        .equals("query.filters.tab", "all")
        .assert_can_see_table_records([pinned.id, plain.id])
        .missing("tabCounts")
        .clone();
    page.deferred("default", &["tabCounts"])
        .load_deferred_props()
        .await
        .equals("tabCounts", json!({ "pinned": 1 }));

    app.halogen()
        .query([("tab", "pinned")])
        .index::<AnnouncementResource>()
        .acting_as(&user)
        .await
        .assert_halogen()
        .equals("query.filters.tab", "pinned")
        .assert_can_see_table_records([pinned.id])
        .assert_can_not_see_table_records([plain.id]);

    // An unknown tab opens the first.
    app.halogen()
        .query([("tab", "archived")])
        .index::<AnnouncementResource>()
        .acting_as(&user)
        .await
        .assert_halogen()
        .equals("query.filters.tab", "all")
        .assert_count_table_records(2);
    Ok(())
}

#[laravel::test]
async fn a_list_without_tabs_counts_nothing_and_says_how_it_is_empty(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.halogen()
        .index::<CommentResource>()
        .acting_as(&user)
        .await
        .assert_halogen()
        .equals("tabCounts", json!(null))
        .missing("query.filters.tab")
        .equals("resource.table.emptyStateHeading", "No comments yet")
        .equals(
            "resource.table.emptyStateDescription",
            "Comments show here once someone writes one.",
        )
        .equals("resource.table.emptyStateIcon", "message-square")
        .equals("resource.table.pollingInterval", 30_000)
        .assert_count_table_records(0);
    Ok(())
}
