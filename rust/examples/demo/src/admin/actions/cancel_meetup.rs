use halogen::form::Textarea;
use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult, Color, Input, Notification};
use laravel::auth::Access;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::newsroom::Newsroom;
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
            .label(Newsroom::MeetupsCancel)
            .color(Color::Danger)
            .slide_over()
            .modal_description_with(|meetup| {
                Newsroom::MeetupsCancelDescription.message_with(&[("title", &meetup.title)])
            })
            .schema((Textarea::new(CancelMeetupInput::reason)
                .helper_text(Newsroom::MeetupsCancelReasonHelp)
                .required()
                .max_length(500)
                .rows(4),))
            .modal_submit_action_label(Newsroom::MeetupsCancel)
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
            Notification::new(Newsroom::MeetupsCancelled.message()).body(meetup.title.clone()),
        ))
    }
}
