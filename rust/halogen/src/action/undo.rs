// The versions are read inside the run's transaction, so that no write that commits after the run passes for the run's
// own.

use std::collections::BTreeSet;

use laravel::cache;
use laravel::context::{self, Context};
use laravel::event::{Event, listener};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::action::builtin_label_key;
use crate::assistant::undone::{self, UndoOrigin};
use crate::events::{ActionRan, BulkActionRan, FieldChange};
use crate::export::owner;
use crate::form::format_states;
use crate::form::passwords::{Passwords, holds_mask};
use crate::i18n;
use crate::panel::AnyPanel;
use crate::resource::{Update, Write, WriteKind, key_segment};
use crate::schema::{BuiltinActionName, Status, ToolUndo, UndoneRun};
use crate::table::option_text;
use crate::version::ExpectedVersion;
use crate::{Notification, NotificationAction, PanelUser, Resource};

// For a toast that never told the server it closed.
const LIFETIME_MINUTES: i64 = 10;

// The parameter of a reversing action's address that names its `PendingReversal`.
const UNDOES: &str = "undoes";

const COLLECTING: &str = "halogen.undo.collecting";

const WRITES: &str = "halogen.undo.writes";

const VERSIONS: &str = "halogen.undo.versions";

#[derive(Serialize, Deserialize)]
struct Written {
    resource: String,
    key: Value,
    changes: Vec<FieldChange>,
}

// Null for a resource that checks no versions.
#[derive(Serialize, Deserialize)]
struct Left {
    resource: String,
    key: Value,
    version: Value,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct PendingUndo {
    owner: String,
    resource: String,
    records: Vec<UndoRecord>,
    restores: Vec<String>,
    // In seconds since the epoch.
    expires_at: i64,
    // The assistant's call that offered it.
    #[serde(default)]
    pub(crate) origin: Option<UndoOrigin>,
}

// The undo of a run that names the action which reverses it, for the assistant's call alone: the action runs at its own
// address, and this says which call its run undoes.
#[derive(Serialize, Deserialize)]
struct PendingReversal {
    owner: String,
    resource: String,
    key: String,
    action: String,
    origin: UndoOrigin,
}

#[derive(Serialize, Deserialize)]
struct UndoRecord {
    key: String,
    version: Value,
    previous: Map<String, Value>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Undone {
    // Of the record that the undo last put back, which the toast of an undo of one record names.
    title: Option<String>,
    // Whether that record came out of the trash.
    from_trash: bool,
    restored: usize,
    kept: usize,
    refused: usize,
    // Why, for the refusals that say more than that the user may not.
    reasons: Vec<String>,
    explained: usize,
}

pub(crate) fn collect() {
    if Context::current().is_some() {
        context::forget_hidden(WRITES);
        context::forget_hidden(VERSIONS);
        context::add_hidden(COLLECTING, true);
    }
}

fn forget() {
    if Context::current().is_some() {
        context::forget_hidden(COLLECTING);
        context::forget_hidden(WRITES);
        context::forget_hidden(VERSIONS);
    }
}

fn is_collecting() -> bool {
    Context::current().is_some() && context::get_hidden::<bool>(COLLECTING) == Some(true)
}

/// Keeps `version`, the version of the record of `resource` whose key is `key` as an undoable run left
/// it, which the generated code reads inside the run's transaction, once the record is written: what
/// the undo then compares, so that a write that committed after the run keeps its values. Nothing
/// happens outside an undoable run, where `version` isn't called.
pub async fn keep_version<F: Future<Output = laravel::Result<Option<Value>>>>(
    resource: &str,
    key: &Value,
    version: impl FnOnce() -> F,
) -> laravel::Result<()> {
    if !is_collecting() {
        return Ok(());
    }
    let mut versions: Vec<Left> = context::get_hidden(VERSIONS).unwrap_or_default();
    versions.push(Left {
        resource: resource.to_owned(),
        key: key.clone(),
        version: version().await?.unwrap_or(Value::Null),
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

fn keep(resource: &str, key: &Value, changes: &[FieldChange]) {
    if !is_collecting() {
        return;
    }
    let mut writes: Vec<Written> = context::get_hidden(WRITES).unwrap_or_default();
    writes.push(Written {
        resource: resource.to_owned(),
        key: key.clone(),
        changes: changes.to_vec(),
    });
    context::add_hidden(WRITES, writes);
}

// The undo that a run names, on the record of `key` under `path`, in place of the automatic one, whose collected writes
// the request's next run would otherwise offer to undo.
pub(crate) async fn offer_own<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    (path, key): (&str, &str),
    undo: &str,
) -> laravel::Result<Option<NotificationAction>> {
    forget();
    let url = panel.url(&format!("{path}/{}", key_segment(key)));
    let offered = resource.actions().undo_offer(user, key, &url, undo).await?;
    let Some(action) = offered else {
        return Ok(None);
    };
    // The renderer can't word a built-in action there as it words the action's own trigger.
    let action = match builtin_label_key(undo, &action.label_text()) {
        Some(label) => action.label(panel.trans(label, &[])),
        None => action,
    };
    let Some(origin) = UndoOrigin::current() else {
        return Ok(Some(action));
    };
    let id = laravel::str::ulid().to_string();
    let pending = PendingReversal {
        owner: owner(user),
        resource: resource.identity().slug().to_owned(),
        key: key.to_owned(),
        action: action.name().to_owned(),
        origin,
    };
    cache::put(&reversal_key(&id), pending, LIFETIME_MINUTES.minutes()).await?;
    Ok(Some(action.run_query(&format!("{UNDOES}={id}"))))
}

// Marks the assistant's call that the run of `action` on `key` undid, which the run's address names. The run stays
// whatever becomes of the mark.
pub(crate) async fn reversed<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    (slug, key, action): (&str, &str, &str),
    query: Option<&str>,
) {
    let Some(id) = form_urlencoded::parse(query.unwrap_or_default().as_bytes())
        .find(|(name, _)| name == UNDOES)
        .map(|(_, id)| reversal_key(&id))
    else {
        return;
    };
    let marked = async {
        let pending = cache::get::<PendingReversal>(&id).await?.filter(|pending| {
            (&*pending.owner, &*pending.resource, &*pending.key, &*pending.action) == (&*owner(user), slug, key, action)
        });
        let Some(PendingReversal { origin, .. }) = pending else {
            return Ok(());
        };
        let undone = UndoneRun {
            restored: 1,
            ..UndoneRun::default()
        };
        undone::marking(Some(&origin), async {
            if cache::forget(&id).await? && undone::mark(panel, user, &origin, undone).await? {
                undone::flash(&origin, undone)?;
            }
            Ok(())
        })
        .await
    };
    if let Err(error) = marked.await {
        laravel::report(error);
    }
}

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
    let writes: Vec<Written> = context::get_hidden(WRITES).unwrap_or_default();
    let versions: Vec<Left> = context::get_hidden(VERSIONS).unwrap_or_default();
    forget();
    let mut records = Vec::new();
    let mut seen = BTreeSet::new();
    let declared = resource.navigation().declared_slug();
    let fields = resource.schema().form_fields();
    let recorded = fields.iter().filter(|field| Passwords::are_recorded_in(field));
    let passwords: Vec<&str> = recorded.map(|field| field.name()).collect();
    for write in writes.into_iter().filter(|write| write.resource == declared) {
        let Some(version) = version_left(&versions, &write) else {
            continue;
        };
        let previous: Map<String, Value> = write
            .changes
            .into_iter()
            // A value whose passwords are masked or left out can't go back, since writing it would lose them.
            .filter(|change| !holds_mask(&change.old) && !holds_mask(&change.new))
            .filter(|change| !passwords.iter().any(|name| *name == change.field))
            .map(|change| (change.field, change.old))
            .collect();
        if previous.is_empty() {
            continue;
        }
        let Some(key) = option_text(&write.key) else {
            continue;
        };
        let Some(key) = resource.reads().route_key_of(user, &key).await? else {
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
        expires_at: expires_at(),
        origin: UndoOrigin::current(),
    };
    cache::put(&cache_key(&id), pending, LIFETIME_MINUTES.minutes()).await?;
    let url = panel.url(&format!("/{slug}/undo/{id}"));
    Ok(Some(NotificationAction::undo(
        panel.trans("actions.undo.label", &[]),
        url,
    )))
}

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
        expires_at: expires_at(),
        origin: UndoOrigin::current(),
    };
    cache::put(&cache_key(&id), pending, LIFETIME_MINUTES.minutes()).await?;
    let url = panel.url(&format!("/{slug}/undo/{id}"));
    Ok(Some(NotificationAction::undo(panel.trans("actions.restore", &[]), url)))
}

pub(crate) async fn offer_bulk<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    action: &str,
    ran: &[String],
) -> laravel::Result<Option<(NotificationAction, bool)>> {
    let slug = resource.identity().slug();
    Ok(if action == BuiltinActionName::Delete.as_str() {
        offer_restore(panel, user, resource, slug, ran)
            .await?
            .map(|action| (action, true))
    } else {
        let ran: BTreeSet<&str> = ran.iter().map(String::as_str).collect();
        offer(panel, user, resource, slug, |key| ran.contains(key))
            .await?
            .map(|action| (action, false))
    })
}

pub(crate) async fn pending<U: PanelUser>(user: &U, slug: &str, id: &str) -> laravel::Result<PendingUndo> {
    cache::get::<PendingUndo>(&cache_key(id))
        .await?
        .filter(|pending| pending.owner == owner(user) && pending.resource == slug)
        .ok_or_else(|| laravel::abort(404))
}

// Of undos at the same time, only the one whose delete removes the entry goes on.
pub(crate) async fn claim(id: &str) -> laravel::Result<()> {
    if !cache::forget(&cache_key(id)).await? {
        return Err(laravel::abort(404));
    }
    Ok(())
}

// After an undo that a rollback left without effect, until the time that the offer had at first. Whether it may run
// again.
pub(crate) async fn give_back(id: &str, pending: &PendingUndo) -> laravel::Result<bool> {
    let left = pending.expires_at - laravel::now().timestamp().as_second();
    if left > 0 {
        cache::put(&cache_key(id), pending, left.seconds()).await?;
    }
    Ok(left > 0)
}

fn expires_at() -> i64 {
    laravel::now().timestamp().as_second() + LIFETIME_MINUTES * 60
}

// `action` of a toast as the undo of a run, offered now.
pub(crate) fn offered(action: &NotificationAction) -> laravel::Result<ToolUndo> {
    Ok(ToolUndo {
        action: action.name().to_owned(),
        expires_at: Timestamp::from_second(expires_at())?.to_string(),
    })
}

// A record that changed since keeps its values, unless the resource checks no versions.
pub(crate) async fn restore<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    pending: &PendingUndo,
    related: &[(&str, &dyn Resource<U>)],
    undone: &mut Undone,
) -> laravel::Result<()> {
    let writes = resource.writes().ok_or_else(|| laravel::abort(404))?;
    for record in &pending.records {
        let mut values = record.previous.clone();
        // The form takes its own values back, not its columns'.
        format_states(resource.schema().form_fields(), &mut values)?;
        let write = Write::new(
            WriteKind::Undo,
            values,
            ExpectedVersion::of_program(Some(record.version.clone())),
        );
        match writes.update(user, &record.key, write, related).await {
            Ok(Update::Saved(saved)) => {
                undone.restored += 1;
                undone.title = saved.title;
            }
            Ok(Update::Conflict(_)) => undone.kept += 1,
            Err(error) if error.status().is_client_error() => undone.refuse(&error),
            Err(error) => return Err(error),
        }
    }
    for key in &pending.restores {
        match writes.restore(user, key).await {
            Ok(title) => {
                undone.restored += 1;
                undone.title = title;
                undone.from_trash = true;
            }
            Err(error) if error.status().is_client_error() => undone.refuse(&error),
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

// As many as a bulk action's toast gives.
const MAX_REASONS: usize = 3;

impl Undone {
    fn refuse(&mut self, error: &laravel::Error) {
        self.refused += 1;
        if matches!(error.status(), StatusCode::FORBIDDEN | StatusCode::NOT_FOUND) {
            return;
        }
        let reason = laravel::errors::public_message(error);
        if !self.reasons.contains(&reason) {
            if self.reasons.len() == MAX_REASONS {
                return;
            }
            self.reasons.push(reason);
        }
        self.explained += 1;
    }

    pub(crate) fn run(&self) -> UndoneRun {
        UndoneRun {
            restored: self.restored as u64,
            kept: self.kept as u64,
            refused: self.refused as u64,
        }
    }

    pub(crate) fn toast<U: PanelUser>(self, panel: &AnyPanel<U>, schema: &crate::schema::Resource) -> Notification {
        let status = self.status();
        if (self.restored, self.kept + self.refused) == (1, 0) {
            let message = if self.from_trash {
                panel.trans("resources.notifications.restored", &[("label", &schema.model_label)])
            } else {
                panel.trans("actions.undo.change_undone", &[])
            };
            return Notification::about(message, self.title);
        }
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
        if self.refused > self.explained {
            lines.push(count("actions.undo.refused", self.refused - self.explained));
        }
        lines.extend(self.reasons);
        let toast = Notification::new(title).status(status);
        if lines.is_empty() {
            toast
        } else {
            toast.body(lines.join(" "))
        }
    }
}

impl Undone {
    fn status(&self) -> Status {
        match (self.restored, self.kept + self.refused) {
            (_, 0) => Status::Success,
            (0, _) => Status::Danger,
            _ => Status::Warning,
        }
    }
}

fn version_left(versions: &[Left], write: &Written) -> Option<Value> {
    versions
        .iter()
        .rev()
        .find(|left| left.resource == write.resource && left.key == write.key)
        .map(|left| left.version.clone())
}

fn cache_key(id: &str) -> String {
    format!("halogen.undo:{id}")
}

fn reversal_key(id: &str) -> String {
    format!("halogen.undo.reversal:{id}")
}

#[cfg(test)]
mod tests {
    use laravel::Application;

    use super::*;

    fn undone(restored: usize, kept: usize, refused: usize) -> Undone {
        Undone {
            restored,
            kept,
            refused,
            ..Undone::default()
        }
    }

    #[test]
    fn an_undo_that_kept_records_is_a_warning_or_a_danger() {
        assert_eq!(undone(3, 0, 0).status(), Status::Success);
        assert_eq!(undone(2, 1, 0).status(), Status::Warning);
        assert_eq!(undone(2, 0, 1).status(), Status::Warning);
        assert_eq!(undone(0, 1, 1).status(), Status::Danger);
    }

    fn application() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    async fn a_refusal_counts_without_a_reason_once_three_are_given(_app: Application) {
        let mut undone = Undone::default();
        undone.refuse(&laravel::abort(403));
        for reason in [
            "The seats are taken.",
            "The seats are taken.",
            "Too late.",
            "Sold.",
            "Closed.",
        ] {
            undone.refuse(&laravel::abort_with(409, reason));
        }
        assert_eq!(undone.reasons, ["The seats are taken.", "Too late.", "Sold."]);
        assert_eq!((undone.refused, undone.explained), (6, 4));
    }

    #[tokio::test]
    async fn collecting_outside_the_application_does_nothing() {
        keep("comments", &Value::from(1), &[]);
        keep_version("comments", &Value::from(1), || async {
            unreachable!("no run collects")
        })
        .await
        .unwrap();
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
        let write = Written {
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
