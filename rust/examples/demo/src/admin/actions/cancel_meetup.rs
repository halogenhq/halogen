use halogen::form::Textarea;
use halogen::{Action, ActionDefinition, ActionResult, Color, Input, Notification};
use laravel::auth::Access;
use laravel::lang;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::relation_managers::MeetupsRelationManager;
use crate::models::{Meetup, MeetupPolicy, User};

/// Calls off a meetup that hasn't started, from the list of a venue's meetups, when the venue falls
/// through. The slide-over keeps the venue's page in view while the organiser writes the reason, which
/// the meetup's event page tells its registrants.
#[derive(Action)]
pub struct CancelMeetup;

#[derive(Input, Serialize, Deserialize)]
pub struct CancelMeetupInput {
    pub reason: String,
}

impl Action<MeetupsRelationManager> for CancelMeetup {
    type Input = CancelMeetupInput;

    fn definition(
        definition: ActionDefinition<Meetup, CancelMeetupInput>,
    ) -> ActionDefinition<Meetup, CancelMeetupInput> {
        definition
            .label("Cancel meetup")
            .past_label("Cancelled the meetup")
            .color(Color::Danger)
            .slide_over()
            .modal_description_with(|meetup| lang::get!("“:title” comes off the calendar.", title = meetup.title))
            .schema((Textarea::new(CancelMeetupInput::reason)
                .helper_text("The event page tells the registrants.")
                .required()
                .max_length(500)
                .rows(4),))
            .modal_submit_action_label("Cancel meetup")
            .visible_with(|meetup| meetup.cancelled_at.is_none() && meetup.starts_at > Timestamp::now())
    }

    async fn authorize(user: &User, meetup: &Meetup) -> laravel::Result<Access> {
        Ok(MeetupPolicy::update(user, meetup))
    }

    async fn handle(meetup: &mut Meetup, _user: &User, input: CancelMeetupInput) -> laravel::Result<ActionResult> {
        meetup
            .update()
            .cancelled_at(Some(Timestamp::now()))
            .cancellation_reason(Some(input.reason))
            .await?;
        Ok(ActionResult::success(
            Notification::new(lang::get!("Meetup cancelled.")).body(meetup.title.clone()),
        ))
    }
}
