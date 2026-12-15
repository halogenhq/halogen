//! Saved views: a list's state that a user keeps under a name, to come back to it in one click, as
//! their default when they open the list, or shared with the team.
//!
//! A view keeps the list's query string, its search, filters, sort, group, tab and page size, with
//! the layout of its columns. Applying it visits the list at its query (D22), so its link is any
//! list's link, and each time it is applied, its state goes through the table's whitelist as it
//! stands. The table and its queries live in the host, so that `halogen` builds without a database
//! driver: `halogen:install --saved-views` writes the model, whose
//! `#[derive(halogen::SavedViewStore)]` implements [`SavedViewStore`](crate::store::SavedViewStore) for it.
//!
//! ```ignore
//! #[model(table = "saved_views")]
//! #[derive(halogen::SavedViewStore)]
//! #[saved_view(user = User)]
//! pub struct SavedView {
//!     pub id: Ulid,
//!     pub user_id: i64,
//!     pub panel: String,
//!     pub resource: String,
//!     pub name: String,
//!     pub state: Json<TableState>,
//!     pub shared: bool,
//!     pub is_default: bool,
//!     pub created_at: Timestamp,
//!     pub updated_at: Timestamp,
//! }
//!
//! Panel::new(AdminPolicy::view_panel).saved_views::<SavedView>()
//! ```

pub(crate) mod store;

pub use self::store::{NewSavedView, SavedViewChanges};
