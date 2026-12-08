//! The contributors' portal at `/write`, the second panel beside the staff's `/admin` (P16): its writers log in on
//! the magazine's own login page and read it in Vietnamese, a new freelance writer signs up and verifies their
//! address, `SubmitForReview` sends a writer's draft to the editors, and the publisher's titles list their staff.

#[path = "../support/mod.rs"]
mod support;

mod login;
mod publications;
mod sign_up;
mod submit_for_review;
