//! The publisher's two titles in the staff's panel (P16): The Forge's staff work under `/admin/forge`, The Anvil's
//! under `/admin/anvil`, and no request of one title reaches, lists, offers or writes a record of the other. The staff
//! that `support::staff` hires work for The Forge, and a test lists them under The Anvil too where they serve both.

#[path = "../support/mod.rs"]
mod support;

mod api;
mod billing;
mod credentials;
mod discussions;
mod isolation;
mod mcp;
mod membership;
mod ownership;
mod pivot;
mod profile;
