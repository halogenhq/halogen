//! The contributors' portal at `/write`, the second panel beside the staff's `/admin` (P16): its writers log in on
//! the magazine's own login page and read it in Vietnamese, or in the English they choose, under the title they write
//! for, a new freelance writer signs up and verifies their address, a writer keeps their own pitches and drafts, and
//! `SubmitForReview` sends a writer's draft to the editors from either panel. A writer's AI client reads their drafts
//! with a token of the portal's own, and a freelance writer deletes their account from their profile.

#[path = "../support/mod.rs"]
mod support;

mod account_deletion;
mod ai_access;
mod drafts;
mod languages;
mod login;
mod sign_up;
mod submit_for_review;
