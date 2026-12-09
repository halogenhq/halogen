//! AI access to a panel (D48, D49): an AI client signs in as a user of the panel, never as a service
//! account, with a credential whose [`Grant`] narrows, and never widens, what the user may do.
//!
//! - [`Scope`]s say what a client may do, `read`, `write`, `delete` and `actions`, each over every
//!   resource or narrowed to one, as `read:posts`.
//! - [`can`] is the one access check of every AI call: the resource's AI access, the credential's
//!   grant and the policy method that the panel calls for the same operation.

mod access;
mod scope;

pub use access::{AiAccess, Decision, Operation, can};
pub use scope::{Grant, ParseScopeError, ResourceScope, Scope};
