use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};
use laravel::time::{ToSpan, today};

use crate::admin::dashboard::DashboardFilters;
use crate::models::{Subscriber, User};

/// The readers who subscribed each day, from the filters' first day, or else over the last 30 days.
pub struct NewSubscribers;

impl Widget for NewSubscribers {
    type User = User;
    type Filters = DashboardFilters;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("New subscribers");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let to = today();
        let from = match context.filters().from {
            Some(from) => from.min(to),
            None => to.checked_sub(29.days())?,
        };
        let days = Trend::count(Subscriber::query(), Subscriber::created_at)
            .per(Interval::Day)
            .between(from, to)
            .await?;
        Ok(ChartWidget::line().trend("Subscribers", &days))
    }
}
