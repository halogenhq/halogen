use halogen::widgets::{Context, EmptyState, Stat, StatsOverviewWidget, Widget};
use halogen::{Icon, ModelResource, ResourcePage};
use laravel::time::Timestamp;

use crate::admin::resources::MeetupResource;
use crate::models::{Meetup, User};

/// The meetups a venue has held and the seats they reserved, under the venue's page, or until it
/// has held one, a link to plan its first for those who may.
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
        if !held().exists().await? {
            let empty = EmptyState::new("No meetups held yet")
                .description("The meetups that the venue hosts show here once they have taken place.")
                .icon(Icon::CalendarDays);
            let empty = match MeetupResource::check_create(context.user()).await?.allowed() {
                true => empty.action("Plan a meetup", MeetupResource::url(ResourcePage::Create)?),
                false => empty,
            };
            return Ok(StatsOverviewWidget::new([]).empty_state(empty));
        }
        Ok(StatsOverviewWidget::new([
            Stat::count::<Meetup>().query(held()).label("Meetups held").await?,
            Stat::sum(Meetup::reserved_seats)
                .query(held())
                .label("Seats reserved")
                .await?,
        ]))
    }
}
