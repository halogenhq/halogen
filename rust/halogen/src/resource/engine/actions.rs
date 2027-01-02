use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use laravel::auth::Access;
use serde_json::Value;

use super::ResourceEngine;
use super::deletes::{DeleteWrite, delete_in};
use super::finders::{find, find_locked};
use super::related_values::{Copied, copied_values};
use super::writer::{Writer, Writing};
use super::writes::{lock_reason, refuse_locked, store_copy, transaction};
use crate::action::bulk::{BULK_CHUNK, BulkRecordAction, BulkRun};
use crate::action::changes;
use crate::action::queued::{self, TimeBudget};
use crate::action::run::RunInput;
use crate::action::undo::keep_version;
use crate::action::{
    ActionResult, BulkCheck, BulkOutcome, DeleteAction, RecordAction, RecordOutcome, Replica, Skip, is_downloading,
};
use crate::activity_log::runs::{self, Written};
use crate::events::{ActionRan, BulkActionRan, Origin};
use crate::form::{FieldAccess, StoredFiles, UploadTarget, detach_files};
use crate::http::precognition::Precognition;
use crate::macro_support::{boxed, dispatch_write, written_by};
use crate::resource::pages::replicated;
use crate::resource::{BoxFuture, ErasedRecord, RecordAbility, SavedRecord, Write, WriteKind};
use crate::schema::BuiltinActionName;
use crate::table::option_text;
use crate::trace::Trace;
use crate::version::ExpectedVersion;
use crate::{Notification, PanelUser, Resource, ResourcePage};

/// A record action's run by a user: the action, with what the resource that shows it brings to the
/// run.
pub struct ActionRun<'a, U> {
    resource: &'a dyn Resource<U>,
    user: &'a U,
    action: &'a RecordAction<U>,
    related: &'a [(&'a str, &'a dyn Resource<U>)],
    uploads: Option<UploadTarget>,
}

impl<U> std::fmt::Debug for ActionRun<'_, U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ActionRun")
            .field("action", &self.action)
            .finish_non_exhaustive()
    }
}

impl<'a, U: PanelUser> ActionRun<'a, U> {
    /// The run of `resource`'s `action` by `user`, with `related`, the resources of its form's
    /// relationships by field.
    pub fn new(
        resource: &'a dyn Resource<U>,
        user: &'a U,
        action: &'a RecordAction<U>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> Self {
        Self {
            resource,
            user,
            action,
            related,
            uploads: None,
        }
    }

    /// The run of the resource's action that the request names `name`, as `publish` or a footer's
    /// `publish.schedule-post`, whose modal's file fields take the uploads made for that name.
    pub fn named(mut self, name: &str) -> Self {
        let slug = self.resource.identity().slug().to_owned();
        self.uploads = Some(UploadTarget::ResourceAction(slug, name.to_owned()));
        self
    }
}

// An `ActionRun` as the engine reads it, whatever its user.
trait RecordRun: Send + Sync {
    fn name(&self) -> &str;

    fn declared_slug(&self) -> &str;

    fn authorize<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()>;

    fn throttle<'a>(&'a self, slug: &'a str, key: &'a str, check: Option<&'a Precognition>) -> BoxFuture<'a, ()>;

    fn replica(&self) -> Option<&Replica>;

    fn field_access(&self) -> BoxFuture<'_, Arc<FieldAccess>>;

    // The result of a `ReplicateAction`'s run, once the create wrote `copy` without the items that `left` names.
    fn replicated<'a>(&'a self, copy: SavedRecord, left: &'a [String]) -> BoxFuture<'a, ActionResult>;

    fn writer(&self) -> Box<dyn Writer + '_>;

    fn selected_records_field(&self) -> Option<&'static str>;

    fn requires_version(&self) -> bool;

    fn leaves_transactions(&self) -> bool;

    fn check_version<'a>(&'a self, expected: &'a ExpectedVersion, current: Option<&'a Value>) -> BoxFuture<'a, ()>;

    // What `DeleteAction::delete_with` deletes the record with, in place of the action's run.
    fn delete_write(&self) -> Option<DeleteWrite<'_>>;

    fn deleted(&self) -> BoxFuture<'_, ActionResult>;

    // The toast that names the record of a built-in's run, whose message is `message` and whose record is `title`.
    fn toast(&self, message: &'static str, title: Option<String>) -> BoxFuture<'_, Notification>;

    fn run<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        input: RunInput,
    ) -> BoxFuture<'a, (ActionResult, StoredFiles)>;
}

impl<U: PanelUser> RecordRun for ActionRun<'_, U> {
    fn name(&self) -> &str {
        self.action.name()
    }

    fn declared_slug(&self) -> &str {
        self.resource.navigation().declared_slug()
    }

    fn authorize<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()> {
        Box::pin(self.action.authorize(self.user, record))
    }

    fn throttle<'a>(&'a self, slug: &'a str, key: &'a str, check: Option<&'a Precognition>) -> BoxFuture<'a, ()> {
        Box::pin(self.action.throttle(self.user, slug, key, check))
    }

    fn replica(&self) -> Option<&Replica> {
        self.action.replica()
    }

    fn field_access(&self) -> BoxFuture<'_, Arc<FieldAccess>> {
        self.resource.schema().field_access(self.user)
    }

    fn replicated<'a>(&'a self, copy: SavedRecord, left: &'a [String]) -> BoxFuture<'a, ActionResult> {
        Box::pin(replicated(self.resource, copy, left))
    }

    fn writer(&self) -> Box<dyn Writer + '_> {
        Box::new(Writing::new(self.user, self.related))
    }

    fn selected_records_field(&self) -> Option<&'static str> {
        self.action.selected_records_field()
    }

    fn requires_version(&self) -> bool {
        self.action.requires_version()
    }

    fn leaves_transactions(&self) -> bool {
        self.action.leaves_transactions()
    }

    fn check_version<'a>(&'a self, expected: &'a ExpectedVersion, current: Option<&'a Value>) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let label = self.resource.identity().model_label();
            self.action.check_version(expected, current, &label).await
        })
    }

    fn delete_write(&self) -> Option<DeleteWrite<'_>> {
        let write = self.action.replaced_delete()?;
        Some(Box::new(|record| write.call(record, self.user)))
    }

    fn deleted(&self) -> BoxFuture<'_, ActionResult> {
        Box::pin(async move {
            let index = ResourcePage::<str>::Index.current_url::<U>(self.resource.identity().slug(), false)?;
            let trash = self.resource.writes().is_some_and(|writes| writes.has_soft_deletes());
            Ok(DeleteAction::deleted(index, trash))
        })
    }

    fn toast(&self, message: &'static str, title: Option<String>) -> BoxFuture<'_, Notification> {
        Box::pin(async move {
            let panel = crate::panel::current::<U>().await?;
            let label = self.resource.identity().model_label();
            Ok(Notification::about(panel.trans(message, &[("label", &label)]), title))
        })
    }

    fn run<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        input: RunInput,
    ) -> BoxFuture<'a, (ActionResult, StoredFiles)> {
        Box::pin(self.action.run(self.user, record, input, self.uploads.as_ref()))
    }
}

/// Runs `run` on the record whose route key is `key`, with the modal's `input`: the record is read
/// again, locked and authorized again inside the run's transaction, which `database_transactions`
/// turns off, since a run that came first may have taken it out of the user's reach.
pub fn run_action<'a, U: PanelUser>(
    engine: Box<dyn ResourceEngine + 'a>,
    run: ActionRun<'a, U>,
    key: &'a str,
    input: RunInput,
    version: &'a ExpectedVersion,
    database_transactions: bool,
) -> BoxFuture<'a, ActionResult> {
    Box::pin(async move { run_on_key(&*engine, &run, key, input, version, database_transactions).await })
}

/// Runs `run` in a relation manager's rows, as [`run_action`] runs one in a resource's. Edit and View
/// open the manager's modals, so they run nothing; Delete and the actions that unlink a record run
/// under their own abilities; a host's action also needs the related policy's `update`.
pub fn run_related_action<'a, U: PanelUser>(
    engine: Box<dyn ResourceEngine + 'a>,
    run: ActionRun<'a, U>,
    key: &'a str,
    input: RunInput,
    version: &'a ExpectedVersion,
    database_transactions: bool,
) -> BoxFuture<'a, ActionResult> {
    Box::pin(async move { run_on_related(&*engine, &run, key, input, version, database_transactions).await })
}

async fn run_on_key(
    engine: &dyn ResourceEngine,
    run: &dyn RecordRun,
    key: &str,
    input: RunInput,
    version: &ExpectedVersion,
    database_transactions: bool,
) -> laravel::Result<ActionResult> {
    let trace = Trace::new(engine.slug(), run.name());
    let record = trace.query(find(engine, key)).await?;
    authorize(engine, run, trace, &record).await?;
    run.throttle(run.declared_slug(), key, input.check.as_ref()).await?;
    let Some(replica) = run.replica() else {
        return run_locked(engine, run, key, input, version, database_transactions).await;
    };
    // The copy is created as the create page creates a record, from the values of the record's edit page, with the
    // create's own transaction and `RecordCreated`.
    let edit = engine.edit_form();
    let writer = run.writer();
    let access = run.field_access().await?;
    let (mut values, left) = boxed(|| copied_values(&edit, &*writer, &access, replica, &record)).await?;
    // The save takes a path only from the record that holds it, which the copy isn't.
    detach_files(edit.form, &mut values).await?;
    let check = input.check;
    let input = replica.input(values, &record);
    let write = Write {
        check,
        ..Write::unversioned(WriteKind::Replica, input)
    };
    let source = Copied {
        record: &record,
        replica,
        access,
    };
    let copy = boxed(|| store_copy(engine, &*writer, edit.form, write, Some(source))).await?;
    run.replicated(copy, &left).await
}

async fn run_on_related(
    engine: &dyn ResourceEngine,
    run: &dyn RecordRun,
    key: &str,
    input: RunInput,
    version: &ExpectedVersion,
    database_transactions: bool,
) -> laravel::Result<ActionResult> {
    let name = run.name();
    let trace = Trace::new(engine.slug(), name);
    let is_one_of = |builtins: &[BuiltinActionName]| builtins.iter().any(|builtin| builtin.as_str() == name);
    if is_one_of(&[BuiltinActionName::Edit, BuiltinActionName::View]) {
        return Err(laravel::abort(404));
    }
    let deletes = is_one_of(&[BuiltinActionName::Delete]);
    if !deletes && !is_one_of(&[BuiltinActionName::Detach, BuiltinActionName::Dissociate]) {
        let record = trace.query(find(engine, key)).await?;
        authorize(engine, run, trace, &record).await?;
        run.throttle(engine.slug(), key, input.check.as_ref()).await?;
        return run_locked(engine, run, key, input, version, database_transactions).await;
    }
    let dissociates = is_one_of(&[BuiltinActionName::Dissociate]);
    // A check is authorized as the run is, and stops before it writes.
    if input.is_check() {
        let record = trace.query(find(engine, key)).await?;
        refuse_other_spelling(engine, &record, key)?;
        trace.authorize(run.authorize(&record)).await?;
        if dissociates {
            refuse_locked(engine, &record).await?;
        }
    }
    engine.authorize_unlink(name).await?;
    if input.is_check() {
        input.stop_check()?;
    }
    transaction(engine.source(), database_transactions, async || {
        let mut record = find_locked(engine, key).await?.ok_or_else(|| laravel::abort(404))?;
        refuse_other_spelling(engine, &record, key)?;
        trace.authorize(run.authorize(&record)).await?;
        if dissociates {
            refuse_locked(engine, &record).await?;
        }
        if run.requires_version() || version.is_compared() {
            let current = engine.edit_form().version_beside(&record, version).await?;
            run.check_version(version, current.as_ref()).await?;
        }
        if deletes {
            let writer = run.writer();
            let title = title_of(engine, &record)?;
            let mut hooks = engine.delete(record, run.delete_write())?;
            boxed(|| delete_in(engine, &*writer, &mut *hooks)).await?;
            return Ok(ActionResult::notify(
                run.toast("resources.notifications.deleted", title).await?,
            ));
        }
        let before = engine.source().record().copy(&record)?;
        match engine.unlink(name, &mut record) {
            Some(unlink) => unlink.await?,
            None => return Err(laravel::abort(404)),
        }
        ran(engine, run, &before, &record).await?;
        if is_one_of(&[BuiltinActionName::Detach]) {
            let key = engine.source().record().key_of(&record)?;
            engine.tell_detached(vec![key]).await?;
        }
        Ok(ActionResult::none())
    })
    .await
}

// A key's type may read a text that isn't how the key is written, such as ` 7`. A program that sends both would run on
// the record twice.
fn refuse_other_spelling(engine: &dyn ResourceEngine, record: &ErasedRecord<'_>, key: &str) -> laravel::Result<()> {
    if engine.source().record().route_key_of(record)? == key {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}

async fn authorize(
    engine: &dyn ResourceEngine,
    run: &dyn RecordRun,
    trace: Trace<'_>,
    record: &ErasedRecord<'_>,
) -> laravel::Result<()> {
    trace.authorize(run.authorize(record)).await?;
    match engine.run_ability(run.name()) {
        Some(ability) => engine.allows(record, ability).await?.authorize(),
        None => Ok(()),
    }
}

async fn run_locked(
    engine: &dyn ResourceEngine,
    run: &dyn RecordRun,
    key: &str,
    mut input: RunInput,
    version: &ExpectedVersion,
    database_transactions: bool,
) -> laravel::Result<ActionResult> {
    let trace = Trace::new(engine.slug(), run.name());
    // The selected records' keys reach the action only for the records in the scope.
    if let Some(field) = run.selected_records_field() {
        let keys = selected_keys(engine, input.values.remove(field)).await?;
        input.values.insert(field.to_owned(), Value::Array(keys));
    }
    let database_transactions = database_transactions && !run.leaves_transactions();
    transaction(engine.source(), database_transactions, async || {
        let mut record = find_locked(engine, key).await?.ok_or_else(|| laravel::abort(404))?;
        authorize(engine, run, trace, &record).await?;
        if run.requires_version() || version.is_compared() {
            let current = engine.edit_form().version_beside(&record, version).await?;
            run.check_version(version, current.as_ref()).await?;
        }
        trace.write(run_record(engine, run, &mut record, input)).await
    })
    .await
}

// The route keys that a run sends in `value`, its input's field that `access_selected_records` names.
pub(crate) fn sent_keys(value: Option<Value>, limit: u64) -> laravel::Result<Vec<Value>> {
    match value {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(keys)) if keys.len() as u64 <= limit => Ok(keys),
        Some(_) => Err(laravel::abort(422)),
    }
}

// The selected records' keys reach the action only for the records that the source finds.
async fn selected_keys(engine: &dyn ResourceEngine, value: Option<Value>) -> laravel::Result<Vec<Value>> {
    let keys = sent_keys(value, engine.table().selection_limit())?;
    let source = engine.source();
    let facts = source.record();
    let wanted: Vec<String> = keys.iter().filter_map(option_text).collect();
    let records = source.find_all(&wanted).await?;
    records
        .iter(engine.slug())
        .map(|record| facts.attribute(&record, facts.route_key))
        .collect()
}

// What the toast of a built-in says that it did to the record.
fn done(action: &str) -> Option<&'static str> {
    let is = |builtin: BuiltinActionName| builtin.as_str() == action;
    if is(BuiltinActionName::Delete) {
        Some("resources.notifications.deleted")
    } else if is(BuiltinActionName::Restore) {
        Some("resources.notifications.restored")
    } else if is(BuiltinActionName::ForceDelete) {
        Some("resources.notifications.force_deleted")
    } else {
        None
    }
}

// The files that the run stored settle as a save's do.
fn run_record<'a>(
    engine: &'a dyn ResourceEngine,
    run: &'a dyn RecordRun,
    record: &'a mut ErasedRecord<'static>,
    input: RunInput,
) -> BoxFuture<'a, ActionResult> {
    Box::pin(changes::collecting(async move {
        let facts = engine.source().record();
        let before = facts.copy(record)?;
        let message = done(run.name());
        let title = match message {
            Some(_) => title_of(engine, record)?,
            None => None,
        };
        let (mut result, files) = match run.delete_write() {
            Some(write) => {
                input.stop_check()?;
                let mut hooks = engine.delete(facts.copy(record)?, Some(write))?;
                delete_in(engine, &*run.writer(), &mut *hooks).await?;
                (run.deleted().await?, StoredFiles::default())
            }
            None => run.run(record, input).await?,
        };
        // A download action's first request checked the run, which its link makes.
        if result.is_pending_download() {
            return Ok(result);
        }
        if let Some(message) = message {
            let toast = run.toast(message, title).await?;
            result = result.or_notify(|| toast);
        }
        let ran = ran(engine, run, &before, record).await;
        files.settle(&ran).await;
        ran.map(|()| result)
    }))
}

// Dispatches `ActionRan` with what `run` changed in `record`, which was `before`, and keeps the version that it left
// `record` at for an undoable run's undo.
async fn ran(
    engine: &dyn ResourceEngine,
    run: &dyn RecordRun,
    before: &ErasedRecord<'_>,
    record: &ErasedRecord<'_>,
) -> laravel::Result<()> {
    let (panel, actor, origin) = run.writer().written_by()?;
    let key = engine.source().record().key_of(record)?;
    keep_version(engine.slug(), &key, || engine.reported_version(record)).await?;
    let written = run.writer().written().of(engine.source().record().json(record)?);
    written
        .during(dispatch_write(ActionRan {
            panel,
            resource: engine.slug().to_owned(),
            key,
            title: engine.reported_title(record)?,
            actor,
            origin,
            action: run.name().into(),
            changes: engine.reported_changes(before, record)?,
            action_changes: changes::reported(),
        }))
        .await
}

// A `BulkRun` as the engine reads it, whatever its user.
trait BulkRuns: Send + Sync {
    fn name(&self) -> &str;

    fn is_atomic(&self) -> bool;

    fn is_all_records(&self) -> bool;

    fn is_download(&self) -> bool;

    /// Whether the run only tells which records its file would take.
    fn waits_for_link(&self) -> bool;

    fn leaves_transactions(&self) -> bool;

    fn outcome(&self, keys: &[String]) -> BulkOutcome;

    fn time_budget(&self) -> BoxFuture<'_, TimeBudget>;

    fn written_by(&self) -> laravel::Result<(String, Value, Origin)>;

    fn written(&self) -> Written;

    // Takes `record`, whose route key is `key`, once the action allows it: it waits for the run that takes the allowed
    // records together when `together` holds, and otherwise runs as `run_on` runs it, in a transaction of its own, while
    // `budget` lasts. One call, and so one boxed future, for each record of the selection.
    fn attempt<'a>(
        &'a self,
        running: Running<'a>,
        record: &'a ErasedRecord<'a>,
        key: &'a str,
        budget: &'a TimeBudget,
        database_transactions: bool,
        together: bool,
    ) -> BoxFuture<'a, Attempt>;

    // Runs the action on the record whose route key is `key`, read again, locked, and authorized again inside its run's
    // transaction, as a record action's is: `false` when it is gone, or the action no longer allows it. A record that
    // changed since the user selected it is skipped, for an action that requires versions.
    fn run_on<'a>(&'a self, running: Running<'a>, key: &'a str) -> BoxFuture<'a, bool>;

    // Runs the action once on the records whose route keys are `keys` together, each read again as `run_on` reads one,
    // and answers the keys of those that it ran on.
    fn run_together<'a>(
        &'a self,
        running: Running<'a>,
        keys: &'a [String],
    ) -> BoxFuture<'a, (Vec<String>, ActionResult)>;
}

// What a bulk run's first look at one record of the selection came to.
enum Attempt {
    Rejected(RecordOutcome),
    // The record waits for the run that takes the allowed records together.
    Held,
    NotAttempted,
    Ran(laravel::Result<bool>),
}

// What a bulk run reads its records through, and what its events carry.
#[derive(Clone, Copy)]
struct Running<'a> {
    engine: &'a dyn ResourceEngine,
    trace: Trace<'a>,
    written_by: &'a (String, Value, Origin),
    written: &'a Written,
}

impl Running<'_> {
    // Dispatches `BulkActionRan` with what the run of `action` changed in `record`, which was `before`, and keeps the
    // version that the run left `record` at, inside its transaction, for an undoable run's undo.
    async fn ran(self, action: &str, before: &ErasedRecord<'_>, record: &ErasedRecord<'_>) -> laravel::Result<()> {
        let Self { engine, written_by, .. } = self;
        let (slug, key) = (engine.slug(), engine.source().record().key_of(record)?);
        let (panel, actor, origin) = written_by.clone();
        keep_version(slug, &key, || engine.reported_version(record)).await?;
        let written = self.written.clone().of(engine.source().record().json(record)?);
        written
            .during(dispatch_write(BulkActionRan {
                panel,
                resource: slug.to_owned(),
                key,
                title: engine.reported_title(record)?,
                actor,
                origin,
                action: action.to_owned(),
                changes: engine.reported_changes(before, record)?,
                action_changes: changes::reported(),
                batch: runs::batch().unwrap_or_default(),
            }))
            .await
    }
}

impl<U: PanelUser> BulkRun<'_, U> {
    async fn allows(&self, engine: &dyn ResourceEngine, record: &ErasedRecord<'_>) -> laravel::Result<bool> {
        Ok(self.action().allows(self.user, record).await? && is_allowed(engine, self.name(), record).await?)
    }

    // Why the action doesn't take `record`, or `None` when it does.
    async fn refusal(
        &self,
        engine: &dyn ResourceEngine,
        record: &ErasedRecord<'_>,
    ) -> laravel::Result<Option<RecordOutcome>> {
        if let Some(rejected) = self.rejection(record).await? {
            return Ok(Some(rejected));
        }
        if !is_allowed(engine, self.name(), record).await? {
            return Ok(Some(RecordOutcome::Rejected(None)));
        }
        let locked = dissociate_lock(engine, self.name(), record).await?;
        Ok(locked.map(|reason| RecordOutcome::Rejected(Some(reason))))
    }

    async fn run_key(&self, running: Running<'_>, key: &str) -> laravel::Result<bool> {
        changes::collecting(self.run_found(running, key)).await
    }

    async fn run_found(&self, running: Running<'_>, key: &str) -> laravel::Result<bool> {
        let Running { engine, trace, .. } = running;
        let Some(mut record) = find_locked(engine, key).await? else {
            return Ok(false);
        };
        if !trace.authorize(self.allows(engine, &record)).await? {
            return Ok(false);
        }
        if self.requires_version() {
            let expected = self.expected_version(key);
            let current = engine.edit_form().version_beside(&record, expected).await?;
            self.check_version(key, current.as_ref()).await?;
        }
        if let Some(reason) = dissociate_lock(engine, self.name(), &record).await? {
            return Err(Skip(reason).into());
        }
        let before = engine.source().record().copy(&record)?;
        let unlinked = match engine.unlink(self.name(), &mut record) {
            Some(unlink) => {
                unlink.await?;
                true
            }
            None => false,
        };
        if !unlinked {
            trace.write(self.run(&mut record)).await?;
        }
        running.ran(self.name(), &before, &record).await?;
        Ok(true)
    }
}

// Why `action` can't dissociate `record`, which writes the record's foreign key as an update does.
async fn dissociate_lock(
    engine: &dyn ResourceEngine,
    action: &str,
    record: &ErasedRecord<'_>,
) -> laravel::Result<Option<String>> {
    if action == BuiltinActionName::Dissociate.as_str() {
        lock_reason(engine, record).await
    } else {
        Ok(None)
    }
}

async fn is_allowed(engine: &dyn ResourceEngine, action: &str, record: &ErasedRecord<'_>) -> laravel::Result<bool> {
    match engine.run_ability(action) {
        Some(ability) => Ok(engine.allows(record, ability).await?.allowed()),
        None => Ok(true),
    }
}

impl<U: PanelUser> BulkRuns for BulkRun<'_, U> {
    fn name(&self) -> &str {
        self.name()
    }

    fn is_atomic(&self) -> bool {
        self.is_atomic()
    }

    fn is_all_records(&self) -> bool {
        self.is_all_records()
    }

    fn is_download(&self) -> bool {
        self.is_download()
    }

    fn waits_for_link(&self) -> bool {
        self.waits_for_link()
    }

    fn leaves_transactions(&self) -> bool {
        self.leaves_transactions()
    }

    fn outcome(&self, keys: &[String]) -> BulkOutcome {
        self.outcome(keys)
    }

    fn time_budget(&self) -> BoxFuture<'_, TimeBudget> {
        Box::pin(TimeBudget::start::<U>())
    }

    fn written_by(&self) -> laravel::Result<(String, Value, Origin)> {
        written_by(self.user)
    }

    fn written(&self) -> Written {
        Written::by(self.user)
    }

    fn attempt<'a>(
        &'a self,
        running: Running<'a>,
        record: &'a ErasedRecord<'a>,
        key: &'a str,
        budget: &'a TimeBudget,
        database_transactions: bool,
        together: bool,
    ) -> BoxFuture<'a, Attempt> {
        Box::pin(async move {
            if let Some(rejected) = running.trace.authorize(self.refusal(running.engine, record)).await? {
                return Ok(Attempt::Rejected(rejected));
            }
            if together {
                if self.is_all_records() && self.requires_version() {
                    let expected = self.expected_version(key);
                    let current = running.engine.edit_form().version_beside(record, expected).await?;
                    if let Err(stale) = self.check_version(key, current.as_ref()).await {
                        return Ok(Attempt::Ran(Err(stale)));
                    }
                }
                return Ok(Attempt::Held);
            }
            if budget.is_spent() {
                return Ok(Attempt::NotAttempted);
            }
            // A run that fails, such as a delete that a foreign key restricts, rolls its record back, so that the
            // outcome still tells what the others did.
            let source = running.engine.source();
            let ran = transaction(source, database_transactions, async || self.run_key(running, key).await).await;
            Ok(Attempt::Ran(ran))
        })
    }

    fn run_on<'a>(&'a self, running: Running<'a>, key: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(self.run_key(running, key))
    }

    fn run_together<'a>(
        &'a self,
        running: Running<'a>,
        keys: &'a [String],
    ) -> BoxFuture<'a, (Vec<String>, ActionResult)> {
        Box::pin(async move {
            let Running { engine, trace, .. } = running;
            let mut records = Vec::with_capacity(keys.len());
            let mut before = Vec::with_capacity(keys.len());
            let mut ran_on = Vec::with_capacity(keys.len());
            for key in keys {
                let Some(record) = find_locked(engine, key).await? else {
                    continue;
                };
                if !trace.authorize(self.allows(engine, &record)).await? {
                    continue;
                }
                if self.requires_version() {
                    let expected = self.expected_version(key);
                    let current = engine.edit_form().version_beside(&record, expected).await?;
                    if self.is_stale(key, current.as_ref()) {
                        continue;
                    }
                }
                before.push(engine.source().record().copy(&record)?);
                records.push(record);
                ran_on.push(key.clone());
            }
            // One left the user's reach since the first look, and the click's toast named the records of the file.
            if is_downloading() && records.len() < keys.len() {
                return Ok((Vec::new(), ActionResult::none()));
            }
            let result = trace.write(self.run_all(&mut records)).await?;
            for (before, record) in before.iter().zip(&records) {
                running.ran(self.name(), before, record).await?;
            }
            Ok((ran_on, result))
        })
    }
}

/// The records that a user selected in a list for a run of a bulk action, with what the page sends
/// beside them.
#[derive(Debug)]
pub struct Selected<'a> {
    /// The route keys of the records.
    pub keys: &'a [String],
    /// The versions that the run is for, by route key.
    pub versions: BTreeMap<String, ExpectedVersion>,
    /// The input of the action's modal.
    pub input: RunInput,
}

/// Runs `action` for `user` on the records that `selected` names, loading them a hundred at a time,
/// once its input passes the action's modal. Each record gets its own transaction, which
/// `database_transactions` turns off, unless the run is atomic or takes the records together. A run
/// during the request stops between two records once it has spent its time, and the outcome tells what
/// it didn't get to. The run of a download that waits for its link only tells which records the file would
/// take, with the [pending download](ActionResult::is_pending_download) that the link runs with.
pub fn run_bulk<'a, U: PanelUser>(
    engine: Box<dyn ResourceEngine + 'a>,
    user: &'a U,
    action: &'a BulkRecordAction<U>,
    selected: Selected<'a>,
    database_transactions: bool,
) -> BoxFuture<'a, BulkOutcome> {
    Box::pin(async move {
        let Selected { keys, versions, input } = selected;
        action.throttle(user, engine.slug(), input.check.as_ref()).await?;
        let names_viewed = input.names_viewed;
        let pending = action.waits_for_link().then(|| input.values.clone());
        let run = action.prepare(user, input).await?.versions(versions);
        let mut outcome = run_on_keys(&*engine, &run, keys, database_transactions, names_viewed).await?;
        if let Some(input) = pending {
            outcome.result = Some(ActionResult::pending_download(action.kept(input)));
        }
        Ok(outcome)
    })
}

/// What `action` would take of the records whose route keys are `keys`, read and checked as [`run_bulk`]
/// reads and checks them, without running it.
pub fn check_bulk<'a, U: PanelUser>(
    engine: Box<dyn ResourceEngine + 'a>,
    user: &'a U,
    action: &'a BulkRecordAction<U>,
    keys: &'a [String],
) -> BoxFuture<'a, BulkCheck> {
    Box::pin(async move {
        let (slug, source) = (engine.slug(), engine.source());
        engine.authorize_unlink(action.name()).await?;
        let ability = engine.run_ability(action.name());
        let mut accesses = HashMap::new();
        for chunk in keys.chunks(BULK_CHUNK) {
            let records = source.find_all(chunk).await?;
            for record in records.iter(slug) {
                let mut access = action.record_access(user, &record).await?;
                if let (Some(granted), Some(ability)) = (&access, ability)
                    && granted.allowed()
                {
                    access = Some(engine.allows(&record, ability).await?);
                }
                if access.as_ref().is_some_and(Access::allowed)
                    && let Some(reason) = dissociate_lock(&*engine, action.name(), &record).await?
                {
                    access = Some(Access::deny(reason));
                }
                accesses.insert(source.record().route_key_of(&record)?, access);
            }
        }
        Ok(BulkCheck::new(keys, accesses))
    })
}

fn run_on_keys<'a>(
    engine: &'a dyn ResourceEngine,
    run: &'a dyn BulkRuns,
    keys: &'a [String],
    database_transactions: bool,
    names_viewed: bool,
) -> BoxFuture<'a, BulkOutcome> {
    Box::pin(async move {
        let (slug, source) = (engine.slug(), engine.source());
        let trace = Trace::new(slug, run.name());
        if run.is_atomic() && source.connection()?.is_none() {
            return Err(laravel::Error::msg(format!(
                "the resource `{slug}` can't run the atomic bulk action `{}`: its records have no transaction to \
                 write every record or none in",
                run.name()
            )));
        }
        engine.authorize_unlink(run.name()).await?;
        let mut outcome = run.outcome(keys);
        // An atomic run and a collection's run take the records that the action allows together, in one transaction,
        // once the selection is read.
        let together = run.is_atomic() || run.is_all_records();
        let database_transactions = database_transactions && !run.leaves_transactions();
        let (mut allowed, mut detached) = (Vec::new(), Vec::new());
        let detaches = run.name() == BuiltinActionName::Detach.as_str();
        let budget = run.time_budget().await?;
        let written_by = &run.written_by()?;
        let running = Running {
            engine,
            trace,
            written_by,
            written: &run.written(),
        };
        for (index, chunk) in keys.chunks(BULK_CHUNK).enumerate() {
            if !together && budget.is_spent() {
                for key in &keys[index * BULK_CHUNK..] {
                    outcome.set(key, None, budget.not_attempted());
                }
                break;
            }
            let records = match trace.query(source.find_all(chunk)).await {
                Ok(records) => records,
                // The records of the chunks before are written, so the user learns of them.
                Err(error) if !together && index > 0 => {
                    laravel::report(error);
                    for key in &keys[index * BULK_CHUNK..] {
                        outcome.set(key, None, RecordOutcome::NotAttempted(None));
                    }
                    break;
                }
                Err(error) => return Err(error),
            };
            let mut found = Vec::new();
            for record in records.iter(slug) {
                let key = source.record().route_key_of(&record)?;
                // Another spelling of a key, which its type also reads, stays rejected.
                if chunk.contains(&key) {
                    found.push((key, record));
                }
            }
            found.sort_by_key(|(key, _)| chunk.iter().position(|selected| selected == key));
            for (key, record) in found {
                if !together {
                    queued::record_started(&key).await;
                }
                let title = match named(engine, &record, names_viewed).await {
                    Ok(title) => title,
                    Err(error) if together => return Err(error),
                    Err(error) => {
                        laravel::report(error);
                        outcome.set(&key, None, RecordOutcome::Failed(None));
                        queued::record_ended(&outcome, &key);
                        continue;
                    }
                };
                match run
                    .attempt(running, &record, &key, &budget, database_transactions, together)
                    .await
                {
                    Err(error) if together => return Err(error),
                    Err(error) => {
                        laravel::report(error);
                        outcome.set(&key, title, RecordOutcome::Failed(None));
                    }
                    Ok(Attempt::Rejected(rejected)) => outcome.set(&key, title, rejected),
                    Ok(Attempt::Held) => {
                        outcome.set(&key, title, RecordOutcome::NotAttempted(None));
                        allowed.push(key.clone());
                    }
                    Ok(Attempt::NotAttempted) => outcome.set(&key, title, budget.not_attempted()),
                    Ok(Attempt::Ran(ran)) => {
                        if detaches && matches!(ran, Ok(true)) {
                            detached.push(source.record().key_of(&record)?);
                        }
                        outcome.record(&key, title, ran);
                    }
                }
                if !together {
                    queued::record_ended(&outcome, &key);
                }
            }
        }
        if !detached.is_empty()
            && let Err(error) = engine.tell_detached(detached).await
        {
            // The records are detached already, so a log that fails is no failure of the run.
            laravel::report(error);
        }
        if allowed.is_empty() {
            return Ok(outcome);
        }
        if run.waits_for_link() {
            for key in &allowed {
                outcome.set(key, None, RecordOutcome::Succeeded);
            }
            return Ok(outcome);
        }
        // The toast of the click named the records of the file, so it has all of them or none.
        if is_downloading() && allowed.len() < keys.len() {
            return Ok(outcome);
        }
        queued::records_started();
        if run.is_all_records() {
            // A file streams once the transaction would be over.
            let database_transactions = database_transactions && !run.is_download();
            run_all(running, run, &allowed, database_transactions, &mut outcome).await;
            queued::records_ended(&outcome).await;
            return Ok(outcome);
        }
        // Each record of an atomic run writes in a savepoint of the run's transaction, so that a `Skip` rolls back its
        // record alone, and any other error the whole run, which then fails the record it came from, and leaves the
        // others not attempted. The run promises that, so it takes its transaction even where the resource's writes run
        // without one.
        let mut failed = None;
        let ran = transaction(source, true, async || {
            for key in &allowed {
                match transaction(source, true, async || run.run_on(running, key).await).await {
                    Err(error) if !error.is::<Skip>() => {
                        failed = Some(key.clone());
                        return Err(error);
                    }
                    ran => outcome.record(key, None, ran),
                }
            }
            Ok(())
        })
        .await;
        if let Err(error) = ran {
            outcome.roll_back(&allowed, failed.as_deref(), &error);
        }
        queued::records_ended(&outcome).await;
        Ok(outcome)
    })
}

async fn run_all(
    running: Running<'_>,
    run: &dyn BulkRuns,
    allowed: &[String],
    database_transactions: bool,
    outcome: &mut BulkOutcome,
) {
    let ran = transaction(running.engine.source(), database_transactions, async || {
        run.run_together(running, allowed).await
    })
    .await;
    match ran {
        Ok((ran_on, result)) => {
            // A record that changed or left the user's reach since the selection was read stays rejected.
            for key in allowed.iter().filter(|key| !ran_on.contains(key)) {
                outcome.set(key, None, RecordOutcome::Rejected(None));
            }
            outcome.collect(&ran_on, result);
        }
        Err(error) => outcome.fail_all(allowed, &error),
    }
}

async fn named(
    engine: &dyn ResourceEngine,
    record: &ErasedRecord<'_>,
    names_viewed: bool,
) -> laravel::Result<Option<String>> {
    if names_viewed && !engine.allows(record, RecordAbility::View).await?.allowed() {
        return Ok(None);
    }
    title_of(engine, record)
}

// The title that the outcome and the toasts name `record` by: the one that the resource's `record_title` gives it, or
// else the value of the column that titles the records, as text.
pub(super) fn title_of(engine: &dyn ResourceEngine, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>> {
    if let Some(title) = engine.own_title(record)? {
        return Ok(Some(title));
    }
    let Some(name) = engine.title_attribute() else {
        return Ok(None);
    };
    if let Some(title) = engine.translated(record, name)? {
        return Ok(Some(title).filter(|title| !title.is_empty()));
    }
    Ok(match engine.source().record().attribute(record, name)? {
        Value::Null => None,
        Value::String(title) => Some(title),
        title => Some(title.to_string()),
    })
}
