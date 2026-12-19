use halogen::Icon;
use halogen::form::{Form, Select};
use halogen::i18n::Label;
use halogen::rich_content::CustomBlock;
use laravel::time::tz::TimeZone;
use laravel::time::{Dates, Timestamp};
use laravel::view::{Html, data, view};
use serde::{Deserialize, Serialize};

use crate::admin::newsroom::Newsroom;
use crate::models::{Meetup, Venue};

/// The chapter's city, whose time a meetup card tells.
const TIMEZONE: &str = "Asia/Ho_Chi_Minh";

/// A card that invites a post's readers to a meetup to come: its title, when and where, which the
/// website draws from the meetup as it stands, so a card follows a meetup that moves or is called off.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct MeetupCard {
    pub meetup_id: i64,
}

impl CustomBlock for MeetupCard {
    const ID: &'static str = "meetup-card";

    fn label() -> Label {
        Newsroom::PostsMeetupCard.into()
    }

    fn icon() -> Option<Icon> {
        Some(Icon::CalendarDays)
    }

    async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> {
        let upcoming = Meetup::query()
            .filter(Meetup::starts_at.ge(Timestamp::now()))
            .filter(Meetup::cancelled_at.is_null())
            .order_by(Meetup::starts_at.asc())
            .get()
            .await?;
        Ok(form.components((Select::new(MeetupCard::meetup_id)
            .label(Newsroom::PostsMeetup)
            .options(upcoming.into_iter().map(|meetup| (meetup.id, meetup.title)))
            .required(),)))
    }

    /// Nothing once the meetup is deleted.
    async fn render(&self) -> laravel::Result<Html> {
        let Some(meetup) = Meetup::find(self.meetup_id).await? else {
            return Ok(Html::default());
        };
        let place = match meetup.venue_id {
            Some(id) => Venue::find(id).await?.map(|venue| venue.name),
            None => Some("Online".to_owned()),
        };
        let zone = TimeZone::get(TIMEZONE)?;
        let when = meetup.starts_at.to_zoned_datetime(zone).format("%A %-d %B %Y, %H:%M");
        view(
            "blocks.meetup-card",
            data! {
                title => meetup.title,
                starts_at => meetup.starts_at.to_string(),
                when,
                place,
                cancelled => meetup.cancelled_at.is_some(),
            },
        )
        .render()
    }
}
