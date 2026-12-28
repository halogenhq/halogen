use halogen::widgets::{ChartWidget, Context, ListUrl, Partition, Widget};
use laravel::lang;

use crate::admin::dashboard::{DashboardFilters, start_of_day};
use crate::admin::resources::PostResource;
use crate::models::{Category, Post, User};

/// The published posts of each section that has any, or of each subsection of the section that the
/// filters name, of those that the user may list: all of them, or those published on the days that
/// the filters name, counted in one grouped query.
#[derive(Widget)]
pub struct PostsByCategory;

impl Widget for PostsByCategory {
    type User = User;
    type Filters = DashboardFilters;
    type Content = ChartWidget;

    /// Names what the chart splits the posts into: the sections, or the chosen section's subsections.
    fn heading(context: &Context<'_, Self>) -> Option<String> {
        Some(match context.filters().category_id {
            Some(_) => lang::get!("Published posts by subsection"),
            None => lang::get!("Published posts by section"),
        })
    }

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let filters = context.filters();
        let days = match (filters.from, filters.to) {
            (None, None) => None,
            _ => {
                let (from, to) = filters.days()?;
                Some((start_of_day(from)?, start_of_day(to.tomorrow()?)?))
            }
        };
        let posts = context.scope::<Post>(Post::query()).filter(Post::published.eq(true));
        let posts = match days {
            Some((from, to)) => posts.filter(Post::published_at.ge(from) & Post::published_at.lt(to)),
            None => posts,
        };
        // A post's section is its category; its subsection is apart, in `subcategory_id`.
        let groups = match filters.category_id {
            Some(section) => {
                let posts = posts.filter(Post::category_id.eq(section));
                Partition::of(posts, Post::subcategory_id)
                    .labels(Category::name)
                    .count()
                    .await?
            }
            None => {
                let sections = Partition::of(posts, Post::category_id).labels(Category::name);
                let sections = match days {
                    // The posts list has no filter on the publication's days.
                    Some(_) => sections,
                    None => sections.url_with(|section| {
                        ListUrl::<PostResource>::new()
                            .filter(Post::published, "true")
                            .filter_named("category", section)
                    }),
                };
                sections.count().await?
            }
        };
        Ok(ChartWidget::doughnut().partition(lang::get!("Posts"), &groups))
    }
}
