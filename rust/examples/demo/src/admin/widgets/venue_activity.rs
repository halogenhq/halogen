use halogen::widgets::{Context, EmptyState, Formatted, Stat, StatsOverviewWidget, Widget};
use halogen::{Icon, ModelResource, ResourcePage};
use laravel::time::Timestamp;

use crate::admin::resources::MeetupResource;
use crate::models::{Meetup, User};

/// The meetups a venue has held, how long ago the last one was, and how many of
/// their seats they reserved, under the venue's page, or until it has held one, a link to plan its first for those who may.
#[derive(Widget)]
pub struct VenueActivity;

impl Widget for VenueActivity {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let Some(venue) = context.record_key().and_then(|key| key.parse::<i64>().ok()) else {
            return Ok(StatsOverviewWidget::new([]));
        };
        let held = || {
            Meetup::query()
                .filter(Meetup::venue_id.eq(venue))
                .filter(Meetup::starts_at.lt(Timestamp::now()))
        };
        let Some(last) = held().order_by(Meetup::starts_at.desc()).first().await? else {
            let empty = EmptyState::new("No meetups held yet")
                .description("The meetups that the venue hosts show here once they have taken place.")
                .icon(Icon::CalendarDays);
            let empty = if MeetupResource::check_create(context.user()).await?.allowed() {
                empty.action("Plan a meetup", MeetupResource::url(ResourcePage::Create)?)
            } else {
                empty
            };
            return Ok(StatsOverviewWidget::new([]).empty_state(empty));
        };
        Ok(StatsOverviewWidget::new([
            Stat::of(held())
                .label("Meetups held")
                .count()
                .await?
                .description("The last one :last")
                .description_value("last", Formatted::since(last.starts_at)),
            Stat::of(held())
                .label("Seats reserved")
                .sum(Meetup::reserved_seats)
                .await?
                // A meetup without a limit reserves no seat.
                .target(held().sum::<i64>(Meetup::capacity).await?),
        ]))
    }
}
