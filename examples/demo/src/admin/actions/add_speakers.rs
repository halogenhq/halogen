use halogen::form::{Form, Repeater, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Fail, Icon, Input};
use laravel::auth::Access;
use laravel::db::Json;
use serde::{Deserialize, Serialize};

use crate::admin::resources::MeetupResource;
use crate::models::{Meetup, MeetupPolicy, Speaker, User};

/// The most speakers a meetup's lineup holds, as its form allows.
const LINEUP: u32 = 8;

/// The guest speakers that a modal adds at the end of a lineup, each with a name, a topic and a
/// length, but no email: a keynote speaker leaves theirs on the meetup's own form.
#[derive(Input, Serialize, Deserialize)]
pub struct AddSpeakersInput {
    pub speakers: Json<Vec<Speaker>>,
}

fn speakers() -> Repeater<AddSpeakersInput, Speaker> {
    Repeater::new(AddSpeakersInput::speakers)
        .schema(|speaker: Form<Speaker>| {
            speaker.columns(2).components((
                TextInput::new(Speaker::name).required().max_length(100),
                TextInput::new(Speaker::topic).required(),
                TextInput::new(Speaker::minutes).required().min_value(5).max_value(120),
            ))
        })
        .item_label(Speaker::name)
        .add_action_label("Add speaker")
        .min_items(1)
        .max_items(LINEUP)
        // The speakers are appended, so their order in the modal doesn't matter.
        .without_reordering()
}

async fn add(meetup: &mut Meetup, speakers: &[Speaker]) -> laravel::Result<()> {
    let mut all = meetup.speakers.0.clone();
    all.extend_from_slice(speakers);
    meetup.update().speakers(Json(all)).await
}

/// Adds speakers at the end of a meetup's lineup.
#[derive(Action)]
pub struct AddSpeakers;

impl Action<MeetupResource> for AddSpeakers {
    type Input = AddSpeakersInput;

    fn definition(
        definition: ActionDefinition<Meetup, AddSpeakersInput>,
    ) -> ActionDefinition<Meetup, AddSpeakersInput> {
        // A long list of speakers needs the room of a panel that slides over the page, and is costly to
        // type again, so a stray click beside the panel leaves it open.
        definition
            .icon(Icon::UserPlus)
            .slide_over()
            .without_closing_by_clicking_away()
            .schema((speakers(),))
    }

    async fn authorize(user: &User, meetup: &Meetup) -> laravel::Result<Access> {
        Ok(MeetupPolicy::update(user, meetup))
    }

    async fn handle(meetup: &mut Meetup, _user: &User, input: AddSpeakersInput) -> laravel::Result<ActionResult> {
        add(meetup, &input.speakers).await?;
        Ok(ActionResult::success("Speakers added."))
    }
}

/// Adds the same speakers to each selected meetup, such as a touring speaker's dates. A tour is
/// announced whole, so the speakers go on every selected meetup or on none: a meetup whose lineup
/// they would take past eight speakers fails the run, and the others keep theirs.
#[derive(Action)]
pub struct AddSpeakersToSelected;

impl BulkAction<MeetupResource> for AddSpeakersToSelected {
    type Input = AddSpeakersInput;

    fn definition(
        definition: ActionDefinition<Meetup, AddSpeakersInput>,
    ) -> ActionDefinition<Meetup, AddSpeakersInput> {
        definition
            .label("Add speakers")
            .icon(Icon::UserPlus)
            .slide_over()
            .schema((speakers(),))
            .atomic()
            .failure_notification_title("Not every meetup got the speakers")
    }

    async fn authorize(user: &User, meetup: &Meetup) -> laravel::Result<Access> {
        Ok(MeetupPolicy::update(user, meetup))
    }

    async fn handle(meetup: &mut Meetup, _user: &User, input: &AddSpeakersInput) -> laravel::Result<()> {
        if meetup.speakers.0.len() + input.speakers.len() > LINEUP as usize {
            return Err(Fail(format!("{}'s lineup is full", meetup.title)).into());
        }
        add(meetup, &input.speakers).await
    }
}
