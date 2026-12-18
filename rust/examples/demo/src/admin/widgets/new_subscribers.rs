use halogen::i18n::Catalog;
use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};

use crate::admin::dashboard::DashboardFilters;
use crate::admin::newsroom::Newsroom;
use crate::models::{Subscriber, User};

/// The readers who subscribed each day of the last 30, or of the days that the filters name.
#[derive(Widget)]
pub struct NewSubscribers;

impl Widget for NewSubscribers {
    type User = User;
    type Filters = DashboardFilters;
    type Content = ChartWidget;

    fn heading(_context: &Context<'_, Self>) -> Option<String> {
        Some(Newsroom::NewSubscribers.message())
    }

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let days =
            Trend::of(context.scope::<Subscriber>(Subscriber::query()), Subscriber::created_at).per(Interval::Day);
        let filters = context.filters();
        let days = match (filters.from, filters.to) {
            (None, None) => days.last(30),
            _ => {
                let (from, to) = filters.days()?;
                days.between(from, to)
            }
        }
        .count()
        .await?;
        Ok(ChartWidget::line().trend(Newsroom::Subscribers.message(), &days))
    }
}
