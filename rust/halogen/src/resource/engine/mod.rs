//! What a resource does with its records, whatever its model and its user: it lists, finds, offers,
//! writes and exports them. `#[halogen::resource]` implements [`ResourceEngine`] over each resource,
//! and the functions here are compiled once for all of them.

pub(crate) mod actions;
pub(crate) mod aggregates;
mod board;
pub(crate) mod boot;
pub(crate) mod children;
pub(crate) mod columns;
pub(crate) mod conditions;
mod cursor;
pub(crate) mod deletes;
pub(crate) mod export;
pub(crate) mod facts;
pub(crate) mod finders;
#[cfg(test)]
pub(super) mod fixtures;
mod full_text;
pub(crate) mod global_search;
pub(crate) mod imports;
pub(crate) mod join_rows;
pub(crate) mod links;
pub(crate) mod list;
pub(crate) mod managers;
pub(crate) mod model;
pub(crate) mod options;
pub(crate) mod order;
mod pages;
pub(crate) mod plugin_values;
pub(crate) mod query;
pub(crate) mod record_files;
pub(crate) mod record_navigation;
pub(crate) mod records;
pub(crate) mod related;
pub(crate) mod related_values;
pub(crate) mod relations;
pub(crate) mod required;
mod search;
pub(crate) mod source;
pub(crate) mod viewer;
pub(crate) mod writer;
pub(crate) mod writes;

use std::collections::BTreeMap;

use laravel::auth::Access;
use laravel::validation::{Rules, Unique};
use serde_json::{Map, Value};

use self::deletes::{DeleteWrite, RecordDelete, TrashHooks, no_trash};
use self::records::Records;
use self::source::{ModelSource, RecordSource};
use self::viewer::Viewer;
use self::writes::{EditForm, RecordSave, SavedPage};
use super::{Abilities, BoxFuture, ErasedRecord};
use crate::events::FieldChange;
use crate::form::input::FormInput;
use crate::table::TableSpec;
use crate::trace::Trace;
use crate::{RecordAbility, schema};

/// A resource as one request reads it: for its viewer, within its query scope, which a nested
/// resource's parent record or a relation manager's owner narrows.
pub trait ResourceEngine: Send + Sync {
    /// The path of the resource's pages under the panel.
    fn slug(&self) -> &str;

    /// The table as declared, which [`Viewer::table`] gives as the viewer sees it.
    fn table(&self) -> &TableSpec;

    /// Where the records come from.
    fn source(&self) -> &dyn RecordSource;

    /// The model's query that the records come from, for what only a query does.
    ///
    /// # Errors
    ///
    /// A `500` for records that come from no model's query, whose resource's boot refuses what only a query does.
    fn query(&self) -> laravel::Result<&ModelSource<'_>> {
        self.source().query().ok_or_else(|| {
            laravel::Error::msg(format!(
                "the records of the resource `{}` come from no model's query",
                self.slug()
            ))
        })
    }

    /// The attributes that a row may carry, or `None` for a resource whose rows carry them all.
    fn index_attributes(&self) -> Option<&[&'static str]>;

    /// The attribute that titles a record.
    fn title_attribute(&self) -> Option<&'static str>;

    /// The title that the resource's `record_title` gives `record`.
    fn own_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>>;

    /// Who reads the records.
    fn viewer(&self) -> &dyn Viewer;

    /// Which of the table's actions take the version of the record that they run on.
    fn versions(&self) -> VersionedActions;

    /// Fails unless the viewer may list the records, as the policy says in a span of `trace`.
    fn authorize_view_any<'a>(&'a self, trace: Trace<'a>) -> BoxFuture<'a, ()>;

    /// What the viewer may do with each of `records`, in their order, with its version where
    /// `shows_versions`.
    fn answers<'a>(&'a self, records: &'a Records, shows_versions: bool) -> BoxFuture<'a, Vec<RowAnswers>>;

    /// The resource's form, as its pages show a record and its saves write one.
    fn edit_form(&self) -> EditForm<'_>;

    /// What the policy says of `ability` on `record` for the viewer.
    fn allows<'a>(&'a self, record: &'a ErasedRecord<'a>, ability: RecordAbility) -> BoxFuture<'a, Access>;

    /// What the viewer may do to `record`: `view`, `update` and `delete`, as the policy allows.
    fn abilities<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Abilities>;

    /// Fails unless the viewer may create a record, as the policy says in a span of `trace`.
    fn authorize_create<'a>(&'a self, trace: Trace<'a>) -> BoxFuture<'a, ()>;

    /// Why the resource's `form_locked` locks the form of `record` for the viewer, if it does.
    fn form_locked<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<String>>;

    /// Changes `values`, the form's values of `record`, as the resource's `mutate_before_fill` does
    /// before the viewer sees them.
    fn fill_form<'a>(&'a self, record: &'a ErasedRecord<'a>, values: &'a mut Map<String, Value>) -> BoxFuture<'a, ()>;

    /// The rules of a save of `record`, or of a create: the resource's `rules` for the viewer, with
    /// an `exists` rule for the key of each relationship.
    fn rules(&self, record: Option<&ErasedRecord<'_>>) -> laravel::Result<Rules>;

    /// The `unique` rule of the form's column `column`, within the request's tenant.
    fn unique_rule(&self, column: &str) -> Option<Unique>;

    /// Takes the values of the form's columns from `form`, decoded as a save takes them.
    fn decode(&self, form: &mut FormInput);

    /// Checks `values` as the whole input of a resource without pages, by the input's own rules and
    /// the resource's `rules` for `record`, and decodes them as the save will: `None` for a resource
    /// whose form validates its values.
    fn check_input<'a>(
        &'a self,
        values: &'a Map<String, Value>,
        record: Option<&'a ErasedRecord<'a>>,
    ) -> Option<BoxFuture<'a, ()>> {
        let _ = (values, record);
        None
    }

    /// The viewer's save of a record, with the extra input that it takes from `form`, where an
    /// action's replaced write writes in place of the model when `replaceable`.
    fn save(&self, form: &mut FormInput, replaceable: bool) -> laravel::Result<Box<dyn RecordSave + '_>>;

    /// The viewer's delete of `record`, which `write` makes in place of the model's when an action
    /// replaces it.
    ///
    /// # Errors
    ///
    /// When the record isn't one of the resource's, or no user is signed in.
    fn delete<'a>(
        &'a self,
        record: ErasedRecord<'static>,
        write: Option<DeleteWrite<'a>>,
    ) -> laravel::Result<Box<dyn RecordDelete + 'a>>;

    /// The hooks that the viewer's restore of a record in the trash runs.
    ///
    /// # Errors
    ///
    /// When the resource keeps no trash, or no user is signed in.
    fn trash_hooks(&self) -> laravel::Result<Box<dyn TrashHooks + '_>> {
        Err(no_trash(self.slug()))
    }

    /// The page and the toast that the resource's hooks choose for `record`, which a save `created`
    /// or updated.
    fn saved_page(&self, record: &ErasedRecord<'_>, created: bool) -> laravel::Result<SavedPage>;

    /// What the policy must let the viewer do with a record beside what the action named `action`
    /// authorizes, as a relation manager's rows ask of the related resource's policy.
    fn run_ability(&self, action: &str) -> Option<RecordAbility> {
        let _ = action;
        None
    }

    /// Refuses the viewer whom the related resource's form locks the foreign key for that the unlink
    /// named `action` clears.
    fn authorize_unlink<'a>(&'a self, action: &'a str) -> BoxFuture<'a, ()> {
        let _ = action;
        Box::pin(async { Ok(()) })
    }

    /// Unlinks `record` from a relation manager's owner, when `action` names one of the built-in
    /// actions that do, in place of a run.
    fn unlink<'a>(&'a self, action: &str, record: &'a mut ErasedRecord<'static>) -> Option<BoxFuture<'a, ()>> {
        let _ = (action, record);
        None
    }

    /// Tells the timeline of a relation manager's owner of the records whose keys are `keys`, which a run detached.
    fn tell_detached(&self, keys: Vec<Value>) -> BoxFuture<'_, ()> {
        let _ = keys;
        Box::pin(async { Ok(()) })
    }

    /// The version of `record` that a run keeps for its undo, by the rule of the resource whose events
    /// it dispatches.
    ///
    /// # Errors
    ///
    /// When the record isn't one of the resource's, or doesn't serialize.
    fn reported_version<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<Value>> {
        Box::pin(async move { self.edit_form().current_version(record).await })
    }

    /// `record`'s value of `column` in the content locale that the request shows, as text, or none for a column that the
    /// panel's driver doesn't translate.
    ///
    /// # Errors
    ///
    /// When the driver can't read the column.
    fn translated(&self, record: &ErasedRecord<'_>, column: &str) -> laravel::Result<Option<String>>;

    /// The title of `record` as the events of the resource that a write dispatches carry it, which leaves out a secret
    /// column's value.
    ///
    /// # Errors
    ///
    /// When the record isn't one of the resource's, or doesn't serialize.
    fn reported_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>>;

    /// What a run changed in `record` since `before`, as the events of the resource that it
    /// dispatches carry it.
    ///
    /// # Errors
    ///
    /// When a record isn't one of the resource's, or doesn't serialize.
    fn reported_changes(
        &self,
        before: &ErasedRecord<'_>,
        record: &ErasedRecord<'_>,
    ) -> laravel::Result<Vec<FieldChange>> {
        self.edit_form().changes(Some(before), Some(record))
    }
}

/// The places of a table's actions that take the version of the record that they run on.
#[derive(Debug, Clone, Default)]
pub struct VersionedActions {
    /// An action of the rows does.
    pub record_actions: bool,
    /// The names of the toolbar's bulk actions that do.
    pub toolbar_actions: Vec<String>,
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
