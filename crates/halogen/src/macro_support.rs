//! What the code that Halogen's macros generate names: `#[halogen::resource]`,
//! `#[halogen::relation_manager]`, `#[halogen::page]`, `#[halogen::database_notification]`,
//! `halogen::columns!` and the derives.
//!
//! An application never names these items: it reaches them through what the macros generate, and
//! the builders, traits and test helpers of the other modules are its API. They are public because
//! the generated code lives in the application's crate, and they change with the macros, outside the
//! stability promise of the rest of the crate.

pub use crate::action::bulk::{BULK_CHUNK, BulkOutcome, BulkRun};
pub use crate::action::input::{Normalize, decode_input};
pub use crate::console::doctor::{DatabaseColumn, DatabaseIndex, Inspection};
pub use crate::form::fields::relation::{RelatedKeys, invalid_choice};
pub use crate::form::input::{FormInput, to_wire};
pub use crate::form::state::live_fields_problem;
pub use crate::model_column::{HasKey, HasQuery, HasUniqueRule, KeyOf};
pub use crate::resource::{
    Abilities, BoxFuture, FormRecord, IndexRecords, Labels, RecordOptions, RecordPage, ResourcePolicy, SavedRecord,
    TableActions, TableQuery, Update, decode_key, edit_attributes, index_attributes, parse_key, version_token,
};
pub use crate::table::columns::image_column::resolve_image_urls;
pub use crate::table::filters::select_filter::option_text;
pub use crate::table::search::{contains_pattern, quote_identifier};
pub use crate::trace::Trace;

use laravel::auth::Authenticatable;
use serde_json::{Map, Value};

use crate::events::PANEL;
use crate::form::FormData;

/// The panel and the actor of a write by `user`, which the write events that the generated code
/// dispatches carry.
pub fn origin<U: Authenticatable>(user: &U) -> laravel::Result<(String, Value)> {
    let panel = laravel::context::get_hidden(PANEL).unwrap_or_default();
    Ok((panel, serde_json::to_value(user.auth_id())?))
}

/// The record that the edit or View page starts from, typed by its model `M`, for its resource's
/// `mutate_before_fill`.
pub fn form_data<M>(record: Map<String, Value>) -> FormData<M> {
    FormData::from_values(record)
}

/// The record that `mutate_before_fill` changed, as the page receives it.
pub fn form_values<M>(data: FormData<M>) -> Map<String, Value> {
    data.into_values()
}
