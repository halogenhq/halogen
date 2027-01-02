use std::collections::BTreeMap;

use serde_json::{Map, Value};

use super::decisions::ReadRecord;
use super::{Abilities, ErasedRecord};
use crate::Notification;
use crate::action::ActionBadges;
use crate::entries::InfolistAccess;
use crate::events::FieldChange;
use crate::form::FieldAccess;
use crate::schema;
use crate::schema::props::{BoardColumnRecords, ColumnSummaries, PlannerRow, RecordGroup, RecordParents};
use crate::version::etag;

/// A page of the list, which [`ResourceReads::index`](super::ResourceReads::index) returns.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexRecords {
    /// The paginator, as the framework serializes it, with each record projected.
    pub records: Value,
    /// What the user may do to each record of the page, by route key.
    pub can: BTreeMap<String, Abilities>,
    /// Where the rows that the table's `record_url` gives a URL lead, by route key: `None` for a row
    /// that isn't a link. Any other row links to its record's page.
    pub record_urls: BTreeMap<String, Option<String>>,
    /// What each record action is on each record of the page, by route key and then by action
    /// name. A record that hides an action has no state for it.
    pub record_actions: BTreeMap<String, BTreeMap<String, schema::RecordActionState>>,
    /// The drawings of the icons that the records' cells and record actions name.
    pub record_icon_nodes: schema::IconNodes,
    /// The names of the bulk actions that each record of the page allows, by route key. Only a
    /// record that allows one can be selected.
    pub bulk_actions: BTreeMap<String, Vec<String>>,
    /// The version of each record that a bulk action requiring versions may select, or that the user
    /// may change in the list, by route key, which the run of that action or the write sends back.
    pub record_versions: BTreeMap<String, Value>,
    /// The groups of the page's records, in order, when the query groups them, with their
    /// summaries when the table's columns have any.
    pub groups: Option<Vec<RecordGroup>>,
    /// The columns of the table's board, in order, when the query lays the list out as one, whose first
    /// records `records` holds.
    pub board_columns: Option<Vec<BoardColumnRecords>>,
    /// The rows of the table's planner, in order, when the query lays the list out as one.
    pub planner_rows: Option<Vec<PlannerRow>>,
    /// Which record each record stands under, when the table has a tree and the page holds every record
    /// in the table's own order.
    pub record_parents: Option<RecordParents>,
    /// The summaries of the table's columns over the page's records, when they have any and the page is one of
    /// several.
    pub page_summaries: Option<ColumnSummaries>,
    /// The summaries of the table's columns over every record that a table widget's query keeps, when they have
    /// any. A list's page reads them after the page instead.
    pub all_summaries: Option<ColumnSummaries>,
    /// The values of the table's lazy columns, by route key and then by column name, when the list's
    /// page asked for them and the table has lazy columns.
    pub lazy_states: Option<BTreeMap<String, Map<String, Value>>>,
    /// The chips of the custom filters that the query sets, by filter name, as their `indicators`
    /// give them.
    pub filter_indicators: BTreeMap<String, Vec<schema::FilterIndicator>>,
    /// What the forms of the filters that the query sets hold, by filter name, with the labels of the
    /// records that they choose.
    pub filter_forms: BTreeMap<String, schema::FilterForm>,
    /// The cursors of the page before and after this one, for a table that loads its pages as the
    /// list scrolls, whose records the list page sends as an infinite scroll prop.
    pub scroll: Option<laravel::inertia::ScrollMetadata>,
    /// Whether the search engine found more records than the list reads of it.
    pub search_capped: bool,
    /// How many records match, and whether more do than that, for a client of a list whose pages count none.
    pub count: Option<(u64, bool)>,
    /// The option of each record of the page, in the page's order, when a relationship select's table
    /// reads the list.
    pub options: Vec<schema::SelectOption>,
}

impl IndexRecords {
    // How many records match, and whether more do than that, for a table that counts them up to `limit`.
    pub(crate) fn matching(&self, limit: Option<u64>) -> (Option<u64>, bool) {
        let total = self.records.get("total").and_then(Value::as_u64);
        match (self.count, total, limit) {
            (Some((count, is_capped)), ..) => (Some(count), is_capped),
            // Past its limit, the count tells only that more records match than the limit (D42).
            (None, Some(total), Some(limit)) if total > limit => (Some(limit), true),
            (None, total, _) => (total, false),
        }
    }
}

/// Records with what the View page loads for one, which [`ResourceReads::viewed_records`] returns.
#[derive(Debug)]
pub struct ViewedRecords {
    /// The records, by route key.
    pub records: BTreeMap<String, ErasedRecord<'static>>,
    /// Whether the user may view the records of each relation that the View page's entries show. A
    /// closure that reads another has no answer.
    pub is_complete: bool,
}

/// The record of the edit or View page as the typed resource reads it, whole, of which
/// [`ResourceReads::edit_record`](super::ResourceReads::edit_record) and
/// [`ResourceReads::view_record`](super::ResourceReads::view_record) make the [`Seen`](super::Seen) record that the page
/// shows.
#[derive(Debug, Clone)]
pub struct FormRecord {
    /// The record that `record` projects, with what the policies said of it as it was read, which the
    /// page's relation managers, sub-navigation and heading read too.
    pub model: ReadRecord,
    /// The record's primary key, as the write events carry it, which names its broadcast channel
    /// whatever its route key.
    pub key: Value,
    /// The record, projected, with the values of the entries that the page shows, by name.
    pub record: Value,
    /// The URLs of the entries that link, by name.
    pub entry_urls: BTreeMap<String, String>,
    /// The actions in the page's header, which `edit_header_actions` and `view_header_actions` list:
    /// by default `ViewAction` and `DeleteAction` on the edit page, and `EditAction` on the View page.
    pub header_actions: Vec<schema::ActionItem>,
    /// What each of them is on the record, by name. The record doesn't show one without a state.
    pub action_states: BTreeMap<String, schema::RecordActionState>,
    /// The badges that those of them that run on no record read for the user, which the page loads
    /// after it shows.
    pub action_badges: ActionBadges,
    /// Whether the policy lets the user `view` the record, which the previews of its private files
    /// require.
    pub can_view: bool,
    /// The page's form where the record has one of its own, and what the user may do with its fields:
    /// with every field read-only when the resource's `form_locked` or the form's `disabled_when`
    /// locks the edit page's, or with the layouts of its related records as their policies let the
    /// user see them.
    pub locked_form: Option<(schema::Form, FieldAccess)>,
    /// What the user may see of the View page's infolist on the record: the entries that their
    /// `visible_for` or `visible_with` hide, and the states of the entries' suffix actions.
    pub infolist: Option<InfolistAccess>,
    /// The keys of the infolist's lazy sections, which the View page loads as they show.
    pub lazy_sections: Vec<String>,
}

/// The record that [`ResourceWrites::store`](super::ResourceWrites::store) or [`ResourceWrites::update`](super::ResourceWrites::update) saved, which the pages redirect to.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedRecord {
    /// The record's route key, which an update may have changed.
    pub key: String,
    /// The record's key, as its model's key column holds it, which a relationship select chooses.
    pub model_key: Value,
    /// What the user may now do to the record.
    pub can: Abilities,
    /// The value of the record's title attribute, which the toast names.
    pub title: Option<String>,
    /// The URL of the page that the resource's `create_page_redirect` or `edit_page_redirect` hook
    /// chooses, if it has one.
    pub redirect: Option<String>,
    /// The toast that the resource's `created_notification` or `saved_notification` hook gives, if it
    /// has one: `Some(None)` sends none.
    pub notification: Option<Option<Notification>>,
}

/// The save that overtook a write, as the record stands after it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Conflict {
    /// The record's values of the fields that the edit page shows.
    pub theirs: Map<String, Value>,
    /// The record's version.
    pub version: Value,
}

impl Conflict {
    pub(crate) fn new(theirs: Map<String, Value>, version: Value) -> Self {
        Self { theirs, version }
    }

    /// The conflict as the page of the record whose route key is `key` receives it.
    pub(crate) fn flashed(self, key: &str) -> schema::Conflict {
        schema::Conflict {
            theirs: self.theirs,
            version: etag(key, &self.version),
        }
    }
}

/// What [`ResourceWrites::update`](super::ResourceWrites::update) did.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "an update's result lives only until the handler that asked for it answers"
)]
pub enum Update {
    /// It saved the record.
    Saved(SavedRecord),
    /// It wrote nothing, because another save changed the record since the version that the write
    /// names.
    Conflict(Conflict),
}

/// What [`ResourceWrites::preview`](super::ResourceWrites::preview) found that a write would do.
#[derive(Debug, Clone, PartialEq)]
pub enum Preview {
    /// The fields that it would change, as its event would carry them.
    Changes(Vec<FieldChange>),
    /// Nothing, because another save changed the record since the version that the write names, as
    /// [`Update::Conflict`] holds it.
    Conflict(Conflict),
}

/// What [`ResourceWrites::reorder`](super::ResourceWrites::reorder) did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reordering {
    /// It wrote each record's new position, and the parent of one that moved in a tree.
    Reordered,
    /// It wrote nothing, because the keys weren't those of every record of the user's scope, or the
    /// tree has no such place, as when a record was added, moved or deleted since the list loaded.
    Changed,
    /// It wrote nothing, because another save changed the record that moves since the version that the
    /// input names.
    Stale,
}
