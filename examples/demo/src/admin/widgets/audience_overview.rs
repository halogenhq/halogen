use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};
use halogen::{Color, Icon};
use laravel::time::Timestamp;

use crate::admin::dashboard::DashboardFilters;
use crate::models::{Comment, CommentStatus, Meetup, Subscriber, SubscriberStatus, User};

/// The editor-in-chief's morning: the subscribers with their 30-day trend, the comments waiting for
/// a moderator, and the meetups ahead.
pub struct AudienceOverview;

impl Widget for AudienceOverview {
    type User = User;
    type Filters = DashboardFilters;
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let subscribed = || Subscriber::query().filter(Subscriber::status.eq(SubscriberStatus::Subscribed));
        let trend = Trend::count(subscribed(), Subscriber::created_at)
            .per(Interval::Day)
            .last(30)
            .await?;
        Ok(StatsOverviewWidget::new([
            Stat::count::<Subscriber>()
                .query(subscribed())
                .label("Subscribers")
                .await?
                .description("New each day over 30 days")
                .description_icon(Icon::TrendingUp)
                .color(Color::Success)
                .chart(trend.iter().map(|day| day.aggregate)),
            Stat::count::<Comment>()
                .query(Comment::query().filter(Comment::status.eq(CommentStatus::Pending)))
                .label("Pending comments")
                .await?,
            Stat::count::<Meetup>()
                .query(Meetup::query().filter(Meetup::starts_at.ge(Timestamp::now())))
                .label("Upcoming meetups")
                .await?,
        ]))
    }
}
