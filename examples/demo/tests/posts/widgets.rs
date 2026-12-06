//! The "Published per week" chart above the posts: it loads after the page, counts the posts that
//! the user may list in weeks stacked by section, follows the list's "My posts" toggle, and shows on
//! a post's edit page.

use app::admin::resources::PostResource;
use app::admin::widgets::PostsPerWeek;
use app::models::{Category, Post, User};
use halogen::schema::{Chart, ChartType, Interval};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

/// The posts that the chart counts, across its weeks and sections.
fn published(chart: &Chart) -> f64 {
    chart.datasets.iter().flat_map(|dataset| &dataset.data).sum()
}

#[laravel::test]
async fn the_chart_counts_the_posts_the_list_shows(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let author = User::factory().author().create().await?;
    let news = create!(Category {
        name: "News",
        slug: "news"
    })
    .await?;
    create!(Post::factory().published() { user: &editor, category_id: news.id }).await?;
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
        .assert_widget_visible::<PostsPerWeek>()
        .equals("headerWidgets.0.heading", "Published per week")
        .equals("footerWidgets", json!([]))
        .missing("widget:posts-per-week");
    let chart = index.widget_data::<PostsPerWeek>().await;
    assert_eq!(chart.chart_type, ChartType::Bar);
    assert!(chart.stacked);
    assert_eq!(chart.interval, Some(Interval::Week));
    assert_eq!(chart.labels.len(), 8);
    let sections: Vec<_> = chart.datasets.iter().map(|dataset| dataset.label.as_str()).collect();
    assert_eq!(sections, ["News", "No section"]);
    assert_eq!(published(&chart), 2.0);
    // This week is still in progress.
    assert!(chart.partial);

    // The "My posts" toggle narrows the chart as it narrows the list.
    let mine = app
        .halogen()
        .filter_named("mine", true)
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen();
    assert_eq!(published(&mine.widget_data::<PostsPerWeek>().await), 1.0);

    // A writer's chart counts their own posts alone.
    let theirs = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    assert_eq!(published(&theirs.widget_data::<PostsPerWeek>().await), 1.0);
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
    assert_eq!(published(&edit.widget_data::<PostsPerWeek>().await), 1.0);
    Ok(())
}
