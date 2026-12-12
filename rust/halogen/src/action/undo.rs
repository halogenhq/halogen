//! The undo of an [undoable](super::ActionDefinition::undoable) action's run.
//!
//! The run's [`ActionRan`] and [`BulkActionRan`] events report each record's values before and
//! after it, inside the run's transaction. While an undoable run lasts, a listener keeps them in the
//! request's hidden context, beside each record's version as the run left it, which the generated
//! code reads inside the same transaction ([`keep_version`]), so that no write that commits after the run
//! passes for the run's own. Once the run ends, [`offer`] stores what puts each record back, its
//! previous values and that version, in the cache, and answers with the "Undo" under the run's
//! toast, whose endpoint [`take`] finds it again for the user who ran it, until the toast closes and
//! forgets it.

use std::collections::BTreeSet;

use laravel::cache;
use laravel::context::{self, Context};
use laravel::event::{Event, listener};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::events::{ActionRan, BulkActionRan, FieldChange, MASKED};
use crate::export::owner;
use crate::form::save_alone;
use crate::http::PanelUser;
use crate::i18n;
use crate::panel::AnyPanel;
use crate::resource::Update;
use crate::schema::Status;
use crate::table::option_text;
use crate::{Notification, NotificationAction, Resource};

/// How long a run's undo works at most, for a toast that never told the server it closed.
const LIFETIME_MINUTES: i64 = 10;

/// The hidden context value that tells the run's events to keep their changes.
const COLLECTING: &str = "halogen.undo.collecting";

/// The hidden context value that holds the changes that the run's events reported.
const WRITES: &str = "halogen.undo.writes";

/// The hidden context value that holds each record's version as the run left it.
const VERSIONS: &str = "halogen.undo.versions";

/// What one of the run's events reported of one record.
#[derive(Serialize, Deserialize)]
struct Write {
    resource: String,
    key: Value,
    changes: Vec<FieldChange>,
}

/// A record's version as the run left it, read inside the run's transaction: null for a resource
/// that checks no versions.
#[derive(Serialize, Deserialize)]
struct Left {
    resource: String,
    key: Value,
    version: Value,
}

/// A run that its toast offers to undo, which the undo's ID names in the cache: the records whose
/// values it puts back, or for a delete on a resource that soft-deletes its records, the route keys
/// of the records that it restores.
#[derive(Serialize, Deserialize)]
pub(crate) struct PendingUndo {
    owner: String,
    resource: String,
    records: Vec<UndoRecord>,
    restores: Vec<String>,
}

/// What puts one record back: its route key, its version as the run left it, and the values of the
/// fields that the run changed, as they were before it.
#[derive(Serialize, Deserialize)]
struct UndoRecord {
    key: String,
    version: Value,
    previous: Map<String, Value>,
}

/// How an undo went: the records that it put back, those that changed since the run and kept their
/// values, and those that the user may no longer write.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Undone {
    restored: usize,
    kept: usize,
    refused: usize,
}

/// Has the events of the run that starts keep what they change, for its undo.
pub(crate) fn collect() {
    if Context::current().is_some() {
        context::forget_hidden(WRITES);
        context::forget_hidden(VERSIONS);
        context::add_hidden(COLLECTING, true);
    }
}

/// Whether the run under way is undoable, so that it keeps the versions that it leaves.
fn is_collecting() -> bool {
    Context::current().is_some() && context::get_hidden::<bool>(COLLECTING) == Some(true)
}

/// Keeps `version`, the version of the record of `resource` whose key is `key` as an undoable run left
/// it, which the generated code reads inside the run's transaction, once the record is written: what
/// the undo then compares, so that a write that committed after the run keeps its values. Nothing
/// happens outside an undoable run, where `version` isn't called.
pub fn keep_version(
    resource: &str,
    key: &Value,
    version: impl FnOnce() -> laravel::Result<Option<Value>>,
) -> laravel::Result<()> {
    if !is_collecting() {
        return Ok(());
    }
    let mut versions: Vec<Left> = context::get_hidden(VERSIONS).unwrap_or_default();
    versions.push(Left {
        resource: resource.to_owned(),
        key: key.clone(),
        version: version()?.unwrap_or(Value::Null),
    });
    context::add_hidden(VERSIONS, versions);
    Ok(())
}

#[listener(at_dispatch)]
async fn action_ran(event: Event<ActionRan>) {
    keep(&event.resource, &event.key, &event.changes);
}

#[listener(at_dispatch)]
async fn bulk_action_ran(event: Event<BulkActionRan>) {
    keep(&event.resource, &event.key, &event.changes);
}

/// Keeps what an event reports of the record of `resource` whose key is `key`, during an undoable run.
fn keep(resource: &str, key: &Value, changes: &[FieldChange]) {
    if !is_collecting() {
        return;
    }
    let mut writes: Vec<Write> = context::get_hidden(WRITES).unwrap_or_default();
    writes.push(Write {
        resource: resource.to_owned(),
        key: key.clone(),
        changes: changes.to_vec(),
    });
    context::add_hidden(WRITES, writes);
}

/// The "Undo" under the toast of the run that just ended on the records of `resource`, at `slug`,
/// its whole slug, under its parent record for a nested resource, for `user`, on those whose route
/// keys `ran` holds: none when the action isn't undoable, or the run changed no form field of a
/// record that the user may still edit. The run's writes name the resource by its declared slug,
/// which a nested resource shares under every parent record. Each record keeps the version that the
/// run left it at, read inside its transaction. The undo is stored until its toast forgets it, for
/// [`LIFETIME_MINUTES`] at most.
pub(crate) async fn offer<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    slug: &str,
    ran: impl Fn(&str) -> bool,
) -> laravel::Result<Option<NotificationAction>> {
    if !is_collecting() {
        return Ok(None);
    }
    let writes: Vec<Write> = context::get_hidden(WRITES).unwrap_or_default();
    let versions: Vec<Left> = context::get_hidden(VERSIONS).unwrap_or_default();
    context::forget_hidden(COLLECTING);
    context::forget_hidden(WRITES);
    context::forget_hidden(VERSIONS);
    let mut records = Vec::new();
    let mut seen = BTreeSet::new();
    let declared = &resource.identity().labels().slug;
    for write in writes.into_iter().filter(|write| &write.resource == declared) {
        let Some(version) = version_left(&versions, &write) else {
            continue;
        };
        let previous: Map<String, Value> = write
            .changes
            .into_iter()
            .filter(|change| change.old != MASKED)
            .map(|change| (change.field, change.old))
            .collect();
        if previous.is_empty() {
            continue;
        }
        let Some(key) = option_text(&write.key) else {
            continue;
        };
        let Some(key) = resource.identity().route_key_of(user, &key).await? else {
            continue;
        };
        if !ran(&key) || !seen.insert(key.clone()) {
            continue;
        }
        // A record that the user may no longer edit has no undo to offer.
        match resource.reads().edit_record(user, &key).await {
            Ok(_) => {}
            Err(error) if error.status().is_client_error() => continue,
            Err(error) => return Err(error),
        }
        records.push(UndoRecord { key, version, previous });
    }
    if records.is_empty() {
        return Ok(None);
    }
    let id = laravel::str::ulid().to_string();
    let pending = PendingUndo {
        owner: owner(user),
        resource: slug.to_owned(),
        records,
        restores: Vec::new(),
    };
    cache::put(&cache_key(&id), pending, LIFETIME_MINUTES.minutes()).await?;
    let url = panel.url(&format!("/{slug}/undo/{id}"));
    Ok(Some(NotificationAction::undo(
        panel.trans("actions.undo.label", &[]),
        url,
    )))
}

/// The "Restore" under the toast of a delete of the records of `resource`, at `slug`, whose route keys
/// are `deleted`: none unless the resource soft-deletes its records and the policy's `restore` lets
/// `user` restore some of them. The undo restores those, until its toast forgets it, for
/// [`LIFETIME_MINUTES`] at most.
pub(crate) async fn offer_restore<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    slug: &str,
    deleted: &[String],
) -> laravel::Result<Option<NotificationAction>> {
    let Some(writes) = resource.writes().filter(|writes| writes.has_soft_deletes()) else {
        return Ok(None);
    };
    let restores = writes.restorable(user, deleted).await?;
    if restores.is_empty() {
        return Ok(None);
    }
    let id = laravel::str::ulid().to_string();
    let pending = PendingUndo {
        owner: owner(user),
        resource: slug.to_owned(),
        records: Vec::new(),
        restores,
    };
    cache::put(&cache_key(&id), pending, LIFETIME_MINUTES.minutes()).await?;
    let url = panel.url(&format!("/{slug}/undo/{id}"));
    Ok(Some(NotificationAction::undo(panel.trans("actions.restore", &[]), url)))
}

/// The undo `id` of a run on the resource at `slug`, once: a `404` when it expired, was used or
/// forgotten, or is another user's or another resource's.
pub(crate) async fn take<U: PanelUser>(user: &U, slug: &str, id: &str) -> laravel::Result<PendingUndo> {
    let key = cache_key(id);
    // Of undos at the same time, only the one whose delete removes the entry goes on.
    let pending = cache::get::<PendingUndo>(&key)
        .await?
        .filter(|pending| pending.owner == owner(user) && pending.resource == slug)
        .ok_or_else(|| laravel::abort(404))?;
    if !cache::forget(&key).await? {
        return Err(laravel::abort(404));
    }
    Ok(pending)
}

/// Puts back each record of `pending` through `resource`'s update of the fields that the run changed
/// alone, under the policy's `update`, the fields' rules and the version that the run left: a record
/// that changed since keeps its values, unless the resource checks no versions. A delete's undo
/// restores each of its records instead, under the policy's `restore`. Run it in one transaction (see
/// [`ResourceIdentity::transaction`](crate::ResourceIdentity::transaction)).
pub(crate) async fn restore<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    pending: PendingUndo,
    related: &[(&str, &dyn Resource<U>)],
    undone: &mut Undone,
) -> laravel::Result<()> {
    let writes = resource.writes().ok_or_else(|| laravel::abort(404))?;
    for record in pending.records {
        save_alone(record.previous.keys().cloned().collect());
        let mut input = record.previous;
        if !record.version.is_null() {
            input.insert("version".into(), record.version);
        }
        match writes.update(user, &record.key, input, related, true).await {
            Ok(Update::Saved(_)) => undone.restored += 1,
            Ok(Update::Conflict(_)) => undone.kept += 1,
            Err(error) if error.status().is_client_error() => undone.refused += 1,
            Err(error) => return Err(error),
        }
    }
    for key in pending.restores {
        match writes.restore(user, &key).await {
            Ok(()) => undone.restored += 1,
            Err(error) if error.status().is_client_error() => undone.refused += 1,
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

impl Undone {
    /// The undo's toast: a success when it put every record back, a warning when it kept some, and a
    /// danger when it put none back, with how many changed since and how many the user may no longer
    /// write, worded with the resource's model labels.
    pub(crate) fn toast<U: PanelUser>(self, panel: &AnyPanel<U>, schema: &crate::schema::Resource) -> Notification {
        let title = match self.restored {
            0 => panel.trans("actions.undo.nothing", &[]),
            _ => panel.trans("actions.undo.undone", &[]),
        };
        let count = |key: &str, count: usize| {
            let label = match count {
                1 => &schema.model_label,
                _ => &schema.plural_model_label,
            };
            i18n::replace(&panel.trans_choice(key, count), &[("label", label)])
        };
        let mut lines = Vec::new();
        if self.kept > 0 {
            lines.push(count("actions.undo.kept", self.kept));
        }
        if self.refused > 0 {
            lines.push(count("actions.undo.refused", self.refused));
        }
        let toast = Notification::new(title).status(self.status());
        match lines.is_empty() {
            true => toast,
            false => toast.body(lines.join(" ")),
        }
    }
}

impl Undone {
    /// A success when the undo put every record back, a danger when it put none back, and a warning
    /// otherwise.
    fn status(self) -> Status {
        match (self.restored, self.kept + self.refused) {
            (_, 0) => Status::Success,
            (0, _) => Status::Danger,
            _ => Status::Warning,
        }
    }
}

/// The version that the run left the record of `write` at, the last that it kept of the record: none
/// when the run kept none, as a run outside a resource's own rows doesn't.
fn version_left(versions: &[Left], write: &Write) -> Option<Value> {
    versions
        .iter()
        .rev()
        .find(|left| left.resource == write.resource && left.key == write.key)
        .map(|left| left.version.clone())
}

/// The cache key of the undo `id`.
fn cache_key(id: &str) -> String {
    format!("halogen.undo:{id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn undone(restored: usize, kept: usize, refused: usize) -> Undone {
        Undone {
            restored,
            kept,
            refused,
        }
    }

    #[test]
    fn an_undo_that_kept_records_is_a_warning_or_a_danger() {
        assert_eq!(undone(3, 0, 0).status(), Status::Success);
        assert_eq!(undone(2, 1, 0).status(), Status::Warning);
        assert_eq!(undone(2, 0, 1).status(), Status::Warning);
        assert_eq!(undone(0, 1, 1).status(), Status::Danger);
    }

    #[test]
    fn collecting_outside_the_application_does_nothing() {
        keep("comments", &Value::from(1), &[]);
        keep_version("comments", &Value::from(1), || unreachable!("no run collects")).unwrap();
        collect();
    }

    fn left_at(resource: &str, key: i64, version: &str) -> Left {
        Left {
            resource: resource.into(),
            key: Value::from(key),
            version: Value::from(version),
        }
    }

    #[test]
    fn an_undo_keeps_the_version_that_the_run_left_inside_its_transaction() {
        let write = Write {
            resource: "comments".into(),
            key: Value::from(7),
            changes: Vec::new(),
        };
        // A bulk run that wrote the record twice left it at its second version; whatever a later
        // write changed after the run committed isn't among them.
        let versions = [
            left_at("comments", 7, "10:00:00.1"),
            left_at("posts", 7, "10:00:00.2"),
            left_at("comments", 8, "10:00:00.3"),
            left_at("comments", 7, "10:00:00.4"),
        ];
        assert_eq!(version_left(&versions, &write), Some(Value::from("10:00:00.4")));
        assert_eq!(version_left(&versions[1..3], &write), None, "no version kept, no undo");
    }
}
