use halogen::widgets::{Context, Interval, ListUrl, Stat, StatsOverviewWidget, Trend, Widget};
use halogen::{Color, Icon};
use laravel::time::Timestamp;

use crate::admin::dashboard::DashboardFilters;
use crate::admin::resources::CommentResource;
use crate::models::{Comment, CommentStatus, Meetup, Subscriber, SubscriberPolicy, SubscriberStatus, User};

/// The editor-in-chief's morning: the readers who subscribed over the last 30 days against the 30
/// before, with their daily trend, for those who may see the readers; the comments waiting for a
/// moderator, which lead to the moderation queue's Pending tab; and the meetups ahead.
#[derive(Widget)]
pub struct AudienceOverview;

impl Widget for AudienceOverview {
    type User = User;
    type Filters = DashboardFilters;
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let mut stats = Vec::with_capacity(3);
        if SubscriberPolicy::view_any(context.user()).allowed() {
            let subscribed = || {
                context
                    .scope::<Subscriber>(Subscriber::query())
                    .filter(Subscriber::status.eq(SubscriberStatus::Subscribed))
            };
            let trend = Trend::count(subscribed(), Subscriber::created_at)
                .per(Interval::Day)
                .last(30)
                .await?;
            stats.push(
                Stat::count::<Subscriber>()
                    .query(subscribed())
                    .label("New subscribers")
                    .compare_previous(Subscriber::created_at, 30)
                    .await?
                    .icon(Icon::Users)
                    .color(Color::Success)
                    .chart(trend.iter().map(|day| day.aggregate)),
            );
        }
        stats.push(
            Stat::count::<Comment>()
                .query(
                    context
                        .scope::<Comment>(Comment::query())
                        .filter(Comment::status.eq(CommentStatus::Pending))
                        .filter(Comment::deleted_at.is_null()),
                )
                .label("Pending comments")
                .await?
                .icon(Icon::MessageSquare)
                .url(ListUrl::<CommentResource>::new().tab("pending").url()?),
        );
        stats.push(
            Stat::count::<Meetup>()
                .query(Meetup::query().filter(Meetup::starts_at.ge(Timestamp::now())))
                .label("Upcoming meetups")
                .await?
                .icon(Icon::CalendarDays),
        );
        Ok(StatsOverviewWidget::new(stats))
    }
}
