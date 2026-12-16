//! What a resource does with its records, whatever its model and its user: it lists, finds, offers and
//! exports them. `#[halogen::resource]` implements [`ResourceEngine`] over each resource, and the
//! functions here are compiled once for all of them.

pub(crate) mod boot;
pub(crate) mod columns;
pub(crate) mod conditions;
pub(crate) mod export;
pub(crate) mod finders;
#[cfg(test)]
mod fixtures;
mod full_text;
pub(crate) mod global_search;
pub(crate) mod list;
pub(crate) mod model;
pub(crate) mod options;
pub(crate) mod order;
mod pages;
pub(crate) mod query;
pub(crate) mod records;
pub(crate) mod relations;
mod search;
pub(crate) mod viewer;

use std::collections::BTreeMap;

use serde_json::Value;

use self::model::ModelFacts;
use self::query::ModelQuery;
use self::records::Records;
use self::viewer::Viewer;
use super::{Abilities, BoxFuture, ErasedRecord};
use crate::schema;
use crate::table::TableSpec;
use crate::trace::Trace;

/// A resource as one request reads it: for its viewer, within its query scope, which a nested
/// resource's parent record or a relation manager's owner narrows.
pub trait ResourceEngine: Send + Sync {
    /// The path of the resource's pages under the panel.
    fn slug(&self) -> &str;

    /// The table as declared, which [`Viewer::table`] gives as the viewer sees it.
    fn table(&self) -> &TableSpec;

    /// What the engine knows of the resource's model.
    fn model(&self) -> &'static ModelFacts;

    /// The attributes that a row may carry, or `None` for a resource whose rows carry them all.
    fn index_attributes(&self) -> Option<&'static [&'static str]>;

    /// The attribute that titles a record.
    fn title_attribute(&self) -> Option<&'static str>;

    /// The title that the resource's `record_title` gives `record`.
    fn own_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>>;

    /// Who reads the records.
    fn viewer(&self) -> &dyn Viewer;

    /// The records that the viewer may reach, those in the trash included.
    fn scoped(&self) -> ModelQuery;

    /// Which of the table's actions take the version of the record that they run on.
    fn versions(&self) -> VersionedActions;

    /// Fails unless the viewer may list the records, as the policy says in a span of `trace`.
    fn authorize_view_any<'a>(&'a self, trace: Trace<'a>) -> BoxFuture<'a, ()>;

    /// What the viewer may do with each of `records`, in their order, with its version where
    /// `shows_versions`.
    fn answers<'a>(&'a self, records: &'a Records, shows_versions: bool) -> BoxFuture<'a, Vec<RowAnswers>>;
}

/// The places of a table's actions that take the version of the record that they run on.
#[derive(Debug, Clone, Copy, Default)]
pub struct VersionedActions {
    /// An action of the rows does.
    pub record_actions: bool,
    /// An action of the toolbar does.
    pub toolbar_actions: bool,
}

/// What the viewer may do with a row's record.
#[derive(Debug, Default)]
pub struct RowAnswers {
    /// `view`, `update` and `delete`, as the policy allows.
    pub can: Abilities,
    /// The state of each of the row's actions, by name, or `None` for a guest, who runs none.
    pub record_actions: Option<BTreeMap<String, schema::RecordActionState>>,
    /// The names of the toolbar's actions that the viewer may run on the record.
    pub bulk_actions: Vec<String>,
    /// The record's version.
    pub version: Option<Value>,
}
