use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};

use crate::models::{Subscriber, User};

/// The readers who subscribed each month of the last year, above the subscribers.
pub struct AudienceGrowth;

impl Widget for AudienceGrowth {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Audience growth");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let months = Trend::count(Subscriber::query(), Subscriber::created_at)
            .per(Interval::Month)
            .last(12)
            .await?;
        Ok(ChartWidget::area().trend("Subscribers", &months))
    }
}
