//! The "Published per week" chart above the posts: it loads after the page, counts the posts that
//! the user may list, follows the list's "My posts" toggle, and shows on a post's edit page.

use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

/// The chart's count of each week.
const DATA: &str = "widget:posts-per-week.datasets.0.data";

/// The posts that the chart counts, across its weeks.
fn published(data: Option<&Value>) -> f64 {
    data.and_then(Value::as_array)
        .expect("the chart has its data")
        .iter()
        .filter_map(|value| value.as_f64())
        .sum()
}

#[laravel::test]
async fn the_chart_counts_the_posts_the_list_shows(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let author = User::factory().author().create().await?;
    create!(Post::factory().published() { user: &editor }).await?;
    create!(Post::factory().published() { user: &author }).await?;
    create!(Post::factory() { user: &author }).await?;
    // Unpublished since: it keeps its publication time, but is no longer out.
    create!(Post::factory() { user: &author, published_at: laravel::now() }).await?;

    let index = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen();
    index
        .equals("headerWidgets.0.name", "posts-per-week")
        .equals("headerWidgets.0.heading", "Published per week")
        .equals("footerWidgets", json!([]))
        .missing("widget:posts-per-week");
    let chart = index.reload_only(&["widget:posts-per-week"]).await;
    chart
        .equals("widget:posts-per-week.type", "bar")
        .has_count("widget:posts-per-week.labels", 8);
    assert_eq!(published(chart.prop(DATA)), 2.0);

    // The "My posts" toggle narrows the chart as it narrows the list.
    let mine = app
        .halogen()
        .filter("mine", 1)
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen();
    let mine = mine.reload_only(&["widget:posts-per-week"]).await;
    assert_eq!(published(mine.prop(DATA)), 1.0);

    // A writer's chart counts their own posts alone.
    let theirs = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let theirs = theirs.reload_only(&["widget:posts-per-week"]).await;
    assert_eq!(published(theirs.prop(DATA)), 1.0);
    Ok(())
}

#[laravel::test]
async fn the_chart_shows_on_a_posts_edit_page(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let post = create!(Post::factory().published() { user: &editor }).await?;

    let edit = app
        .halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen();
    edit.equals("headerWidgets.0.name", "posts-per-week");
    let chart = edit.reload_only(&["widget:posts-per-week"]).await;
    assert_eq!(published(chart.prop(DATA)), 1.0);
    Ok(())
}
