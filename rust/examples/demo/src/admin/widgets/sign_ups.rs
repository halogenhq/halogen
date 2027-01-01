use halogen::Icon;
use halogen::widgets::{Context, Stat, StatRange, StatsOverviewWidget, Widget};

use crate::models::{Subscriber, SubscriberStatus, User};

/// The readers who subscribed over the last 30 days against the 30 before, above the subscribers, or
/// over the days, the month or the quarter so far that the community team reports to a sponsor.
#[derive(Widget)]
pub struct SignUps;

impl Widget for SignUps {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let subscribed = context
            .scope::<Subscriber>(Subscriber::query())
            .filter(Subscriber::status.eq(SubscriberStatus::Subscribed));
        let sign_ups = Stat::of(subscribed)
            .label("New subscribers")
            .compare_previous(Subscriber::created_at, 30)
            .ranges(
                context,
                [
                    StatRange::days(7),
                    StatRange::days(30),
                    StatRange::days(90),
                    StatRange::MonthToDate,
                    StatRange::QuarterToDate,
                ],
            )
            .count()
            .await?
            .icon(Icon::Users);
        Ok(StatsOverviewWidget::new([sign_ups]))
    }
}
