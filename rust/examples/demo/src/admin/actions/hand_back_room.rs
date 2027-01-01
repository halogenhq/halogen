use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use halogen_signature::SignatureValue;
use laravel::auth::Access;
use laravel::lang;
use serde::{Deserialize, Serialize};

use crate::admin::room_return::room_return;
use crate::models::{Meetup, MeetupPolicy, User};

/// Hands the room back once the evening is over: the organiser passes the tablet to the venue's caretaker, who signs
/// that it was returned in good order.
#[derive(Action)]
pub struct HandBackRoom;

#[derive(Input, Serialize, Deserialize)]
pub struct HandBackRoomInput {
    pub room_return: SignatureValue,
}

impl Action for HandBackRoom {
    type Model = Meetup;
    type User = User;
    type Input = HandBackRoomInput;

    fn definition(
        definition: ActionDefinition<Meetup, HandBackRoomInput>,
    ) -> ActionDefinition<Meetup, HandBackRoomInput> {
        definition
            .label("Hand back the room")
            .past_label("Handed back the room")
            .icon(Icon::Signature)
            .schema([room_return().input(HandBackRoomInput::room_return).required()])
            .visible_with(Meetup::has_used_its_room)
    }

    async fn authorize(user: &User, meetup: &Meetup) -> laravel::Result<Access> {
        let access = MeetupPolicy::update(user, meetup);
        if access.allowed() && room_return().is_signed(meetup).await? {
            return Ok(Access::deny(lang::get!("The venue has its room back")));
        }
        Ok(access)
    }

    async fn handle(meetup: &mut Meetup, _user: &User, input: HandBackRoomInput) -> laravel::Result<ActionResult> {
        room_return().sign(meetup, input.room_return).await?;
        Ok(ActionResult::success(lang::get!("Room handed back")))
    }
}
