use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
use laravel::time::Timestamp;

use crate::models::{Meetup, User};

/// The meetups a venue has held and the seats they reserved, under the venue's page.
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
        Ok(StatsOverviewWidget::new([
            Stat::count::<Meetup>().query(held()).label("Meetups held").await?,
            Stat::sum(Meetup::reserved_seats)
                .query(held())
                .label("Seats reserved")
                .await?,
        ]))
    }
}
