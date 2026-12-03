use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};

use crate::models::{Tag, User};

/// The tags above the tag list, which count those that its search finds.
pub struct TagsOverview;

impl Widget for TagsOverview {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let tags = context.scope::<Tag>(Tag::query());
        let stat = match context.table_query().and_then(|query| query.search.as_deref()) {
            Some(search) => Stat::count::<Tag>()
                .query(tags.filter(Tag::name.contains(search)))
                .await?
                .description(format!("Named like “{search}”")),
            None => Stat::count::<Tag>().query(tags).await?,
        };
        Ok(StatsOverviewWidget::new([stat]))
    }
}
