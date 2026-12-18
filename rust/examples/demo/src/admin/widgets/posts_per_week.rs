use halogen::i18n::Catalog;
use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};

use crate::admin::newsroom::Newsroom;
use crate::models::{Category, Post, User};

/// The posts published in each of the last eight weeks, stacked by section, above the posts: those
/// the user may list, or their own while the list's "My posts" toggle is on.
#[derive(Widget)]
pub struct PostsPerWeek;

impl Widget for PostsPerWeek {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    fn heading(_context: &Context<'_, Self>) -> Option<String> {
        Some(Newsroom::PublishedPerWeek.message())
    }

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        // An unpublished post keeps its publication time, but no longer counts as published.
        let posts = context.scope::<Post>(Post::query()).filter(Post::published.eq(true));
        let mine = context
            .table_query()
            .and_then(|query| query.filters.get("mine"))
            .is_some_and(|mine| mine.is_on());
        let posts = posts.when(mine, |posts| posts.filter(Post::user_id.eq(context.user().id)));
        let sections = context
            .scope::<Category>(Category::query())
            .filter(Category::parent_id.is_null())
            .order_by(Category::name.asc())
            .get()
            .await?;
        let weekly = |posts| Trend::of(posts, Post::published_at).per(Interval::Week).last(8).count();
        let mut chart = ChartWidget::bar().stacked();
        for section in sections {
            let weeks = weekly(posts.clone().filter(Post::category_id.eq(section.id))).await?;
            chart = chart.trend(section.name, &weeks);
        }
        // A post filed in no section yet shows apart, once there is one.
        let unfiled = weekly(posts.filter(Post::category_id.is_null())).await?;
        if unfiled.iter().any(|week| week.aggregate > 0.0) {
            chart = chart.trend(Newsroom::NoSection.message(), &unfiled);
        }
        Ok(chart)
    }
}
