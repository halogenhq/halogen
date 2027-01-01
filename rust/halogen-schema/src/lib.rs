//! Rust types for Halogen's [schema](https://halogenhq.dev/docs/0.x/shared/schema), page props and notifications.
//!
//! Builders in `halogen` produce these types for Inertia responses. [`PageComponent`] identifies each
//! page, and [`props`] defines its payload. Applications can import them through `halogen::schema`.
//!
//! ```
//! use halogen_schema::{Notification, Status};
//!
//! let notification: Notification = serde_json::from_str(
//!     r#"{"title":"Product saved","status":"success"}"#,
//! )?;
//! assert_eq!(notification.status, Status::Success);
//! Ok::<(), serde_json::Error>(())
//! ```
//!
//! # Versions
//!
//! Every [`Resource`] and [`Page`] carries [`VERSION`] as `v`. Schema v1 stays open until
//! Halogen 1.0. Its corpus in `conformance/corpus/v1` pins the wire for every language.
//! After 1.0, optional additions keep the schema version. Breaking changes increment it,
//! and renderers must still accept the preceding version.
//!
//! A release may add an optional field to any public struct, and a variant to any enum. Build only the
//! structs that have [`Default`], and end the literal with `..Default::default()`.

#![warn(missing_docs, missing_debug_implementations)]

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

mod action;
mod activity;
mod ai;
mod api;
mod assistant;
mod color;
mod components;
pub mod contract;
#[cfg(test)]
mod corpus;
mod custom;
#[cfg(test)]
mod defaults;
mod discussion;
mod expr;
mod filter;
mod flash;
mod form_state;
mod global_search;
mod icon;
pub mod names;
mod navigation;
mod notification;
mod page;
mod panel;
pub mod props;
mod render_hook;
mod resource;
mod screens;
mod table;
#[cfg(test)]
mod tests;
mod upload;
mod width;

pub use action::*;
pub use activity::{
    ActivityChange, ActivityEntry, ActivityKind, ActivityOrigin, ActivityOriginKind, ActivityPage,
    ActivityRestorePreview, ActivityRestoreWrite, ActivityRestoredFrom,
};
pub use ai::{AiScope, ConsentResource, ConsentScope, OauthAuthorizeProps, OauthClientInfo, OauthServer};
pub use api::{AcceptedRun, ActionRunResult, PanelActionResult, RecordPage, RunState, RunStatus};
pub use assistant::*;
pub use color::Color;
pub use components::*;
pub use discussion::{
    Discussion, DiscussionAnswer, DiscussionAnswerRead, DiscussionAnswerStatus, DiscussionAssistant,
    DiscussionMailState, DiscussionMailWrite, DiscussionMessage, DiscussionMessageWrite, DiscussionPosted,
    DiscussionThread, DiscussionUser,
};
pub use expr::{Expr, Operand, in_locale};
pub use filter::*;
pub use flash::{Conflict, Flash, RevealedValue, RevealedValues, UndoneCall};
pub use form_state::{FieldPatch, FormActionResult, FormStatePatch};
pub use global_search::*;
pub use icon::{Icon, IconAlias, IconElement, IconNodes, LUCIDE_VERSION};
pub use navigation::*;
pub use notification::*;
pub use page::PageComponent;
pub use panel::*;
pub use render_hook::{RenderHook, RenderHookComponent};
pub use resource::*;
pub use screens::*;
pub use table::*;
pub use upload::{UploadRequest, UploadTarget, UploadToken};
pub use width::Width;

/// The schema version carried by every [`Resource`] and [`Page`] as `v`.
pub const VERSION: u32 = 1;

/// The `v` marker of a payload. It always serializes as [`VERSION`] and rejects any other version.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Version;

impl Serialize for Version {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u32(VERSION)
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u32::deserialize(deserializer)? {
            VERSION => Ok(Version),
            v => Err(de::Error::custom(format_args!(
                "unsupported schema version {v}, expected {VERSION}"
            ))),
        }
    }
}
