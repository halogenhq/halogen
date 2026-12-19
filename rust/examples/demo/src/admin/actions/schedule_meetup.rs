use halogen::form::{DateTimePicker, Step, TextInput, ToggleButtons};
use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult, HasColor, HasIcon, HasOptions, Input, ResourcePage};
use laravel::auth::Access;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::{MeetupResource, VenueResource};
use crate::models::{Meetup, MeetupKind, MeetupPolicy, User, Venue};

/// Meetups run on Hanoi time, whatever the organiser's own zone.
const TIMEZONE: &str = "Asia/Ho_Chi_Minh";

/// Plans a meetup at the venue that an organiser is reading about, in two steps: what the night is,
/// then when it runs. The meetup takes the venue's capacity and opens on its edit page, where the
/// organiser fills in the rest.
#[derive(Action)]
pub struct ScheduleMeetup;

#[derive(Input, Serialize, Deserialize)]
pub struct ScheduleMeetupInput {
    pub title: String,
    pub kind: MeetupKind,
    pub starts_at: Timestamp,
    pub ends_at: Option<Timestamp>,
}

impl Action<VenueResource> for ScheduleMeetup {
    type Input = ScheduleMeetupInput;

    fn definition(
        definition: ActionDefinition<Venue, ScheduleMeetupInput>,
    ) -> ActionDefinition<Venue, ScheduleMeetupInput> {
        definition
            .label(Newsroom::MeetupsSchedule)
            .steps([
                Step::new(Newsroom::MeetupsScheduleEvent).schema((
                    TextInput::new(ScheduleMeetupInput::title).required().max_length(255),
                    ToggleButtons::new(ScheduleMeetupInput::kind)
                        .options(MeetupKind::options())
                        .colors(MeetupKind::colors())
                        .icons(MeetupKind::icons())
                        .default(MeetupKind::Talk)
                        .required()
                        .grouped(),
                )),
                Step::new(Newsroom::MeetupsScheduleTime).schema((
                    DateTimePicker::new(ScheduleMeetupInput::starts_at)
                        .required()
                        .timezone(TIMEZONE),
                    DateTimePicker::new(ScheduleMeetupInput::ends_at)
                        .timezone(TIMEZONE)
                        .after(ScheduleMeetupInput::starts_at),
                )),
            ])
            .modal_submit_action_label(Newsroom::MeetupsScheduleSubmit)
    }

    async fn authorize(user: &User, _venue: &Venue) -> laravel::Result<Access> {
        Ok(MeetupPolicy::create(user))
    }

    async fn handle(venue: &mut Venue, _user: &User, input: ScheduleMeetupInput) -> laravel::Result<ActionResult> {
        let meetup = Meetup::create()
            .venue_id(venue.id)
            .title(input.title)
            .kind(input.kind)
            .starts_at(input.starts_at)
            .ends_at(input.ends_at)
            .capacity(Some(venue.capacity))
            .await?;
        Ok(ActionResult::success(Newsroom::MeetupsScheduled.message())
            .redirect(MeetupResource::url(ResourcePage::Edit(&meetup.id))?))
    }
}
