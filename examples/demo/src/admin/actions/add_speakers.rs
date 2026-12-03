use halogen::action::PageAction;
use halogen::form::{Form, Repeater, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Icon, Input, Notification, Status};
use laravel::auth::Access;
use laravel::db::Json;
use laravel::time::civil;
use serde::{Deserialize, Serialize};

use crate::admin::pages::ProfilePage;
use crate::admin::resources::MeetupResource;
use crate::models::{Meetup, Speaker, User};

/// The speakers that a modal adds, each with a name, a topic and a length, but no email: a keynote
/// speaker leaves theirs on the meetup's own form.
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
        .min_items(1)
        .max_items(8)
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
        definition.icon(Icon::UserPlus).schema((speakers(),))
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(meetup: &mut Meetup, _user: &User, input: AddSpeakersInput) -> laravel::Result<ActionResult> {
        add(meetup, &input.speakers).await?;
        Ok(ActionResult {
            notification: Some(Notification::new("Speakers added.").status(Status::Success)),
            ..ActionResult::default()
        })
    }
}

/// Adds the same speakers to each selected meetup, such as a panel that tours them.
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
            .schema((speakers(),))
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(meetup: &mut Meetup, _user: &User, input: &AddSpeakersInput) -> laravel::Result<()> {
        add(meetup, &input.speakers).await
    }
}

/// Proposes an evening meetup that the user's speakers give, from the profile page. Authors write
/// posts, and propose no meetup.
#[derive(Action)]
pub struct ProposeMeetup;

impl PageAction<ProfilePage> for ProposeMeetup {
    type Input = AddSpeakersInput;

    fn definition(definition: ActionDefinition<(), AddSpeakersInput>) -> ActionDefinition<(), AddSpeakersInput> {
        definition
            .label("Propose a meetup")
            .icon(Icon::CalendarPlus)
            .schema((speakers(),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.is_author() {
            true => Access::deny("Authors can't propose meetups."),
            false => Access::allow(),
        })
    }

    async fn handle(user: &User, input: AddSpeakersInput) -> laravel::Result<ActionResult> {
        Meetup::create()
            .title(format!("{}'s meetup", user.name))
            .starts_at(civil::time(18, 0, 0, 0))
            .speakers(input.speakers)
            .await?;
        Ok(ActionResult {
            notification: Some(Notification::new("Meetup proposed.").status(Status::Success)),
            ..ActionResult::default()
        })
    }
}
