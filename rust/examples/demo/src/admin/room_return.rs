//! The magazine's side of the Signature plugin (`halogen-signature`): the caretaker of a meetup's venue signs on the
//! organiser's tablet that the room was returned in good order.

use halogen::ability;
use halogen_signature::Signature;

use crate::models::{Meetup, MeetupPolicy};

/// What the caretaker agrees to.
pub const STATEMENT: &str = "The room was returned in good order.";

/// The caretaker's signature, as a meetup's action, its page and its form read it.
pub fn room_return() -> Signature<Meetup> {
    Signature::new("room_return")
        .label("Room accepted by")
        .statement(STATEMENT)
        .clearable_for(ability!(MeetupPolicy::clear_room_return))
}
