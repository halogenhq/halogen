//! Collaborative rich text: a [`RichEditor`](crate::form::RichEditor) made
//! [`collaborative`](crate::form::RichEditor::collaborative) is one shared Yjs document per record
//! and field, which the users who may edit the record write together, each seeing the others'
//! carets.
//!
//! The document syncs as a draft that never touches the record: the server merges each update into
//! the draft with `yrs`, relays it to the other browsers on the document's channel, and the draft is
//! the field's value in each open form, which reaches the record only through a save. The drafts
//! live in a table of the host's, with its migration and its model, which
//! `halogen:install --collaboration` writes and whose `#[derive(halogen::CollaborationDraftStore)]`
//! implements [`CollaborationDraftStore`](crate::store::CollaborationDraftStore) for it, and `halogen:prune` deletes the drafts left idle
//! past the panel's retention.
//!
//! ```ignore
//! #[model(table = "halogen_collaboration_drafts")]
//! #[derive(halogen::CollaborationDraftStore)]
//! pub struct CollaborationDraft {
//!     pub id: Ulid,
//!     pub panel: String,
//!     pub resource: String,
//!     pub record_key: String,
//!     pub field: String,
//!     pub state: Vec<u8>,
//!     pub version: i64,
//!     pub created_at: Timestamp,
//!     pub updated_at: Timestamp,
//! }
//!
//! Panel::new(AdminPolicy::view_panel).collaboration_drafts::<CollaborationDraft>()
//! ```
//!
//! Why an HTTP route rather than Reverb's client events, and why the server merges:
//! `roadmap/research/collaborative-text-transport-2026-12-08.md`.

pub(crate) mod drafts;
mod nesting;
pub(crate) mod sync;

pub use self::drafts::{Document, Draft};
