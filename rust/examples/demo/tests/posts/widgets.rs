//! The "Published per week" chart above the posts: it loads once it scrolls into view, counts the
//! posts that the user may list in weeks stacked by section, follows the list's "My posts" toggle,
//! and shows on the list alone.

use crate::support::{ActingAsStaff, forge};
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
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let news = create!(Category {
        publication: &forge,
        name: "News",
        slug: "news"
    })
    .await?;
    create!(Post::factory().published() { user: &editor, category_id: news.id })
        .recycle(&forge)
        .await?;
    create!(Post::factory().published() { user: &author })
        .recycle(&forge)
        .await?;
    create!(Post::factory() { user: &author }).recycle(&forge).await?;
    // Unpublished since: it keeps its publication time, but is no longer out.
    create!(Post::factory() { user: &author, published_at: laravel::now() })
        .recycle(&forge)
        .await?;

    let index = app
        .halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    index
        .assert_widget_visible::<PostsPerWeek>()
        .equals("headerWidgets.0.heading", "Published per week")
        .equals("headerWidgets.0.whenVisible", true)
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
        .tenant(&forge)
        .filter_named("mine", true)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    assert_eq!(published(&mine.widget_data::<PostsPerWeek>().await), 1.0);

    // A writer's chart counts their own posts alone.
    let theirs = app
        .halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&author)
        .await
        .assert_halogen();
    assert_eq!(published(&theirs.widget_data::<PostsPerWeek>().await), 1.0);
    Ok(())
}

#[laravel::test]
async fn the_chart_stays_above_the_list(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;
    let panel = app.halogen::<User>().tenant(&forge);

    // A post's own pages are about the post: they neither list the chart nor compute it, even when a
    // reload asks for it.
    for (url, component) in [
        (panel.edit_url::<PostResource>(post.id), "Halogen/Resources/Edit"),
        (panel.show_url::<PostResource>(post.id), "Halogen/Resources/View"),
    ] {
        let page = app.get(&url).acting_as_staff(&editor).await;
        let version = page.assert_inertia().page().version.clone();
        page.assert_halogen()
            .equals("headerWidgets", json!([]))
            .missing("widget:posts-per-week");
        app.get(&url)
            .header("x-inertia", "true")
            .header("x-inertia-version", version)
            .header("x-inertia-partial-component", component)
            .header("x-inertia-partial-data", "widget:posts-per-week")
            .acting_as_staff(&editor)
            .await
            .assert_halogen_partial_reload()
            .missing("widget:posts-per-week");
    }
    Ok(())
}
