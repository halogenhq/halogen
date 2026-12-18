use halogen::custom::CustomPage;
use halogen::i18n::Catalog;
use halogen::i18n::timezone;
use halogen::widgets::{Context, CustomWidget, Widget};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::admin::dashboard::DashboardFilters;
use crate::admin::newsroom::Newsroom;
use crate::admin::pages::CalendarPage;
use crate::models::{Location, Meetup, User, Venue};

/// What the `NextMeetup` component receives, which
/// `resources/js/halogen/next-meetup.schema.json` describes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NextMeetupData {
    /// None when no meetup is planned.
    pub title: Option<String>,
    /// When it starts, in RFC 3339.
    pub starts_at: Option<String>,
    /// The venue's name, or none for an online meetup.
    pub venue: Option<String>,
    /// The venue's place on the map.
    pub location: Option<Location>,
    /// The calendar of the meetup's month.
    pub calendar_url: Option<String>,
}

impl CustomWidget for NextMeetupData {
    const COMPONENT: &'static str = "NextMeetup";
}

/// The next meetup, with its venue's place on the map.
#[derive(Widget)]
pub struct NextMeetup;

impl Widget for NextMeetup {
    type User = User;
    type Filters = DashboardFilters;
    type Content = NextMeetupData;

    fn heading(_context: &Context<'_, Self>) -> Option<String> {
        Some(Newsroom::NextMeetup.message())
    }

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<NextMeetupData> {
        let next = Meetup::query()
            .filter(Meetup::starts_at.ge(Timestamp::now()))
            .order_by(Meetup::starts_at.asc())
            .first()
            .await?;
        let Some(meetup) = next else {
            return Ok(NextMeetupData {
                title: None,
                starts_at: None,
                venue: None,
                location: None,
                calendar_url: None,
            });
        };
        let venue = match meetup.venue_id {
            Some(id) => Venue::find(id).await?,
            None => None,
        };
        let month = meetup.starts_at.to_zoned_datetime(timezone()).date().strftime("%Y-%m");
        Ok(NextMeetupData {
            calendar_url: Some(format!("{}?month={month}", CalendarPage::url()?)),
            title: Some(meetup.title),
            starts_at: Some(meetup.starts_at.to_string()),
            location: venue.as_ref().and_then(|venue| venue.location),
            venue: venue.map(|venue| venue.name),
        })
    }
}
