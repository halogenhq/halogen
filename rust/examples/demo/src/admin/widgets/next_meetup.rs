use halogen::ResourcePage;
use halogen::i18n::Catalog;
use halogen::i18n::timezone;
use halogen::widgets::{Context, CustomWidget, Widget};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::admin::dashboard::DashboardFilters;
use crate::admin::newsroom::Newsroom;
use crate::admin::resources::MeetupResource;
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
    /// The meetups' calendar in the meetup's month.
    pub calendar_url: Option<String>,
    /// The card's words in the reader's language.
    pub words: NextMeetupWords,
}

/// The `NextMeetup` card's words in the reader's language.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NextMeetupWords {
    pub none: String,
    pub in_person: String,
    pub online: String,
    pub when: String,
    #[serde(rename = "where")]
    pub where_: String,
    pub calendar: String,
    pub open_map: String,
}

impl NextMeetupWords {
    fn new() -> Self {
        Self {
            none: Newsroom::NoMeetupPlanned.message(),
            in_person: Newsroom::InPerson.message(),
            online: Newsroom::MeetupOnline.message(),
            when: Newsroom::MeetupWhen.message(),
            where_: Newsroom::MeetupWhere.message(),
            calendar: Newsroom::CalendarMonth.message(),
            open_map: Newsroom::OpenMap.message(),
        }
    }
}

impl NextMeetupData {
    /// The card while no meetup is planned.
    pub fn none() -> Self {
        Self {
            title: None,
            starts_at: None,
            venue: None,
            location: None,
            calendar_url: None,
            words: NextMeetupWords::new(),
        }
    }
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
            return Ok(NextMeetupData::none());
        };
        let venue = match meetup.venue_id {
            Some(id) => Venue::find(id).await?,
            None => None,
        };
        let day = meetup.starts_at.to_zoned_datetime(timezone()).date();
        Ok(NextMeetupData {
            calendar_url: Some(format!(
                "{}?layout=calendar&date={day}",
                MeetupResource::url(ResourcePage::Index)?
            )),
            title: Some(meetup.title),
            starts_at: Some(meetup.starts_at.to_string()),
            location: venue.as_ref().and_then(|venue| venue.location),
            venue: venue.map(|venue| venue.name),
            words: NextMeetupWords::new(),
        })
    }
}
