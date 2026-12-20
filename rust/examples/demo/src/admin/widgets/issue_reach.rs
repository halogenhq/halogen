use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};

use crate::admin::newsroom::Newsroom;
use crate::models::{Delivery, Issue, User};

/// How a sent issue does above its page: the readers whom its emails have reached, which fills while it goes out, and,
/// once the newsletter's provider reports on an issue that tracks its opens, how many of them opened it.
#[derive(Widget)]
pub struct IssueReach;

impl Widget for IssueReach {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let issue = match context.record_key().and_then(|key| key.parse::<i64>().ok()) {
            Some(key) => Issue::find(key).await?,
            None => None,
        };
        let Some((issue, reached)) = issue.and_then(|issue| issue.reached.map(|reached| (issue, reached))) else {
            return Ok(StatsOverviewWidget::new([]));
        };
        let mut stats = vec![Stat::new(Newsroom::IssuesReached, reached).target(issue.readers)];
        if issue.track_opens
            && let Some(delivery) = Delivery::query()
                .filter(Delivery::issue_id.eq(issue.id))
                .first()
                .await?
        {
            stats.push(Stat::new(Newsroom::IssuesOpened, delivery.opened).target(delivery.delivered));
        }
        Ok(StatsOverviewWidget::new(stats))
    }
}
