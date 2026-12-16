use serde_json::{Map, Value};

use super::ResourceEngine;
use super::finders::{find, find_locked};
use super::model::ModelFacts;
use super::writes::{changes, transaction};
use crate::action::bulk::BULK_CHUNK;
use crate::action::queued::TimeBudget;
use crate::action::undo::keep_version;
use crate::action::{ActionResult, BulkOutcome, RecordOutcome, Skip};
use crate::events::{ActionRan, BulkActionRan, FieldChange, Origin};
use crate::form::StoredFiles;
use crate::macro_support::dispatch_write;
use crate::resource::{BoxFuture, ErasedRecord};
use crate::trace::Trace;

/// A record action as the engine runs it: the typed action, with the user who runs it, behind the
/// record that the engine reads as the resource's.
pub trait RecordRun: Send + Sync {
    /// The action's name.
    fn name(&self) -> &str;

    /// Fails unless `record` offers the action to the user.
    fn authorize<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()>;

    /// Counts the run on the record whose route key is `key` against the action's rate limit.
    fn throttle<'a>(&'a self, key: &'a str) -> BoxFuture<'a, ()>;

    /// For a `ReplicateAction`, the run that creates the copy of `record` through the create form.
    fn replicate<'a>(&'a self, record: &'a ErasedRecord<'a>) -> Option<BoxFuture<'a, ActionResult>>;

    /// The field of the action's input that holds the keys of the list's selected records.
    fn selected_records_field(&self) -> Option<&'static str>;

    /// Whether a run carries the record's version.
    fn requires_version(&self) -> bool;

    /// Refuses a run whose `sent` version isn't `current`, the locked record's.
    fn check_version<'a>(&'a self, sent: Option<&'a str>, current: Option<&'a Value>) -> BoxFuture<'a, ()>;

    /// Runs the action on `record`, or deletes it through the resource for an action that replaces
    /// the delete, with the files that the run stored.
    fn run<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        input: Map<String, Value>,
    ) -> BoxFuture<'a, (ActionResult, StoredFiles)>;

    /// The panel, the user's key and the origin that the run's event carries.
    ///
    /// # Errors
    ///
    /// When the user's key doesn't serialize.
    fn written_by(&self) -> laravel::Result<(String, Value, Origin)>;
}

/// Runs `run` on the record whose route key is `key`, with the modal's `input`: the record is read
/// again, locked and authorized again inside the run's transaction, which `database_transactions`
/// turns off, since a run that came first may have taken it out of the user's reach.
pub fn run_action<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    run: &'a dyn RecordRun,
    key: &'a str,
    input: Map<String, Value>,
    version: Option<&'a str>,
    database_transactions: bool,
) -> BoxFuture<'a, ActionResult> {
    Box::pin(async move {
        let engine = &*engine;
        let trace = Trace::new(engine.slug(), run.name());
        let record = trace.query(find(engine, key)).await?;
        trace.authorize(run.authorize(&record)).await?;
        run.throttle(key).await?;
        if let Some(replicate) = run.replicate(&record) {
            return replicate.await;
        }
        let mut input = input;
        // The selected records' keys reach the action only for the records in the scope.
        if let Some(field) = run.selected_records_field() {
            let keys = selected_keys(engine, input.remove(field)).await?;
            input.insert(field.to_owned(), Value::Array(keys));
        }
        let edit = engine.edit_form();
        transaction(edit.model, database_transactions, async || {
            let mut record = find_locked(engine, key).await?.ok_or_else(|| laravel::abort(404))?;
            trace.authorize(run.authorize(&record)).await?;
            if run.requires_version() || version.is_some() {
                let current = edit.current_version(&record)?;
                run.check_version(version, current.as_ref()).await?;
            }
            trace.write(run_record(engine, run, &mut record, input)).await
        })
        .await
    })
}

async fn selected_keys(engine: &dyn ResourceEngine, value: Option<Value>) -> laravel::Result<Vec<Value>> {
    let keys = match value {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(keys)) if keys.len() as u64 <= engine.table().selection_limit() => keys,
        Some(_) => return Err(laravel::abort(422)),
    };
    let model = engine.model();
    let wanted: Vec<_> = keys.iter().filter_map(|key| model.decode_route_key(key)).collect();
    let records = engine
        .scoped()
        .filter(model.route_key_column().is_in(wanted))
        .get()
        .await?;
    records
        .iter(engine.slug())
        .map(|record| model.attribute(&record, model.route_key))
        .collect()
}

// Dispatches `ActionRan` with what the run changed in the form's columns, and keeps the version that the run left the
// record at for an undoable run's undo. The files that the run stored settle as a save's do.
fn run_record<'a>(
    engine: &'a dyn ResourceEngine,
    run: &'a dyn RecordRun,
    record: &'a mut ErasedRecord<'static>,
    input: Map<String, Value>,
) -> BoxFuture<'a, ActionResult> {
    Box::pin(async move {
        let edit = engine.edit_form();
        let before = edit.model.copy(record)?;
        let (result, files) = run.run(record, input).await?;
        // A download action's first request checked the run, which its link makes.
        if result.is_pending_download() {
            return Ok(result);
        }
        let ran = async {
            let (panel, actor, origin) = run.written_by()?;
            let key = edit.model.key_of(record)?;
            keep_version(engine.slug(), &key, || edit.current_version(record))?;
            dispatch_write(ActionRan {
                panel,
                resource: engine.slug().to_owned(),
                key,
                actor,
                origin,
                action: run.name().into(),
                changes: changes(edit.model, edit.writes, Some(&before), Some(record))?,
            })
            .await
        }
        .await;
        files.settle(&ran).await;
        ran.map(|()| result)
    })
}

/// A bulk action's run as the engine drives it over the selected records: the typed run, with the
/// user who runs it and what a record's write reports.
pub trait BulkRuns: Send + Sync {
    /// The action's name.
    fn name(&self) -> &str;

    /// Whether the run takes the allowed records in one transaction, which fails as a whole.
    fn is_atomic(&self) -> bool;

    /// Whether the action runs once on every allowed record together.
    fn is_all_records(&self) -> bool;

    /// Whether the run compares each record's version with the one that the selection read.
    fn requires_version(&self) -> bool;

    /// Whether `current` isn't the version that the selection read of the record whose route key
    /// is `key`.
    fn is_stale(&self, key: &str, current: Option<&Value>) -> bool;

    /// Refuses the record whose route key is `key` when `current` isn't the version that the
    /// selection read of it.
    fn check_version<'a>(&'a self, key: &'a str, current: Option<&'a Value>) -> BoxFuture<'a, ()>;

    /// The outcome of the run on `keys`, each not attempted until the run gets to it.
    fn outcome(&self, keys: &[String]) -> BulkOutcome;

    /// The time that the run may spend during the request.
    fn time_budget(&self) -> BoxFuture<'_, TimeBudget>;

    /// Why the action doesn't take `record`, or `None` when it does.
    fn rejection<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<RecordOutcome>>;

    /// Whether the action takes `record`, read again and locked.
    fn allows<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, bool>;

    /// Runs the action on `record`, in a span of `trace`.
    fn run<'a>(&'a self, trace: Trace<'a>, record: &'a mut ErasedRecord<'static>) -> BoxFuture<'a, ()>;

    /// Runs the action once on `records` together.
    fn run_all<'a>(&'a self, records: &'a mut Vec<ErasedRecord<'static>>) -> BoxFuture<'a, ActionResult>;

    /// The record's title, as the outcome names it.
    ///
    /// # Errors
    ///
    /// When the record isn't one of the run's.
    fn title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>>;

    /// The record's version, which an undoable run keeps.
    ///
    /// # Errors
    ///
    /// When the record isn't one of the run's.
    fn version(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<Value>>;

    /// What the run changed in `record` since `before`, as the write events carry it.
    ///
    /// # Errors
    ///
    /// When a record isn't one of the run's.
    fn changes(&self, before: &ErasedRecord<'_>, record: &ErasedRecord<'_>) -> laravel::Result<Vec<FieldChange>>;

    /// The panel, the user's key and the origin that the run's events carry.
    ///
    /// # Errors
    ///
    /// When the user's key doesn't serialize.
    fn written_by(&self) -> laravel::Result<(String, Value, Origin)>;
}

/// Runs `run` on the records whose route keys are `keys`, loading them a hundred at a time.
/// Each record gets its own transaction, which `database_transactions` turns off, unless the run is
/// atomic or takes the records together. A run during the request stops between two records once it
/// has spent its time, and the outcome tells what it didn't get to.
pub fn run_bulk<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    run: &'a dyn BulkRuns,
    keys: &'a [String],
    database_transactions: bool,
) -> BoxFuture<'a, BulkOutcome> {
    Box::pin(async move {
        let engine = &*engine;
        let (slug, model) = (engine.slug(), engine.model());
        let trace = Trace::new(slug, run.name());
        let mut outcome = run.outcome(keys);
        // An atomic run and a collection's run take the records that the action allows together, in one transaction,
        // once the selection is read.
        let together = run.is_atomic() || run.is_all_records();
        let mut allowed = Vec::new();
        let budget = run.time_budget().await?;
        for (index, chunk) in keys.chunks(BULK_CHUNK).enumerate() {
            if !together && budget.is_spent() {
                for key in &keys[index * BULK_CHUNK..] {
                    outcome.set(key, None, budget.not_attempted());
                }
                break;
            }
            let wanted = model.parse_route_keys(chunk);
            let records = trace
                .query(engine.scoped().filter(model.route_key_column().is_in(wanted)).get())
                .await?;
            for record in records.iter(slug) {
                let key = model.route_key_of(&record)?;
                let title = run.title(&record)?;
                if let Some(rejected) = trace.authorize(run.rejection(&record)).await? {
                    outcome.set(&key, title, rejected);
                    continue;
                }
                if together {
                    outcome.set(&key, title, RecordOutcome::NotAttempted(None));
                    allowed.push(key);
                    continue;
                }
                if budget.is_spent() {
                    outcome.set(&key, title, budget.not_attempted());
                    continue;
                }
                // A run that fails, such as a delete that a foreign key restricts, rolls its record back, so that the
                // outcome still tells what the others did.
                let ran = transaction(model, database_transactions, async || {
                    run_key(engine, run, trace, &key).await
                })
                .await;
                outcome.record(&key, title, ran);
            }
        }
        if allowed.is_empty() {
            return Ok(outcome);
        }
        if run.is_all_records() {
            run_all(engine, run, trace, &allowed, database_transactions, &mut outcome).await;
            return Ok(outcome);
        }
        // Each record of an atomic run writes in a savepoint of the run's transaction, so that a `Skip` rolls back its
        // record alone, and any other error the whole run, which then fails the record it came from, and leaves the
        // others not attempted. The run promises that, so it takes its transaction even where the resource's writes run
        // without one.
        let mut failed = None;
        let ran = transaction(model, true, async || {
            for key in &allowed {
                match transaction(model, true, async || run_key(engine, run, trace, key).await).await {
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
        Ok(outcome)
    })
}

async fn run_all(
    engine: &dyn ResourceEngine,
    run: &dyn BulkRuns,
    trace: Trace<'_>,
    allowed: &[String],
    database_transactions: bool,
    outcome: &mut BulkOutcome,
) {
    let model = engine.model();
    let ran = transaction(model, database_transactions, async || {
        let mut records = Vec::with_capacity(allowed.len());
        let mut ran_on = Vec::with_capacity(allowed.len());
        for key in allowed {
            let Some(record) = find_locked(engine, key).await? else {
                continue;
            };
            if trace.authorize(run.allows(&record)).await? {
                if run.requires_version() && run.is_stale(key, run.version(&record)?.as_ref()) {
                    continue;
                }
                records.push(record);
                ran_on.push(key.clone());
            }
        }
        let before = copies(model, &records)?;
        let result = trace.write(run.run_all(&mut records)).await?;
        for (before, record) in before.iter().zip(&records) {
            bulk_ran(engine, run, before, record).await?;
        }
        Ok((ran_on, result))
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

fn copies(model: &ModelFacts, records: &[ErasedRecord<'static>]) -> laravel::Result<Vec<ErasedRecord<'static>>> {
    records.iter().map(|record| model.copy(record)).collect()
}

// Runs a bulk action on the selected record whose route key is `key`, read again, locked, and authorized again inside
// its run's transaction, as a record action's is: `false` when it is gone, or the action no longer allows it. A record
// that changed since the user selected it is skipped, for an action that requires versions.
fn run_key<'a>(
    engine: &'a dyn ResourceEngine,
    run: &'a dyn BulkRuns,
    trace: Trace<'a>,
    key: &'a str,
) -> BoxFuture<'a, bool> {
    Box::pin(async move {
        let Some(mut record) = find_locked(engine, key).await? else {
            return Ok(false);
        };
        if !trace.authorize(run.allows(&record)).await? {
            return Ok(false);
        }
        if run.requires_version() {
            run.check_version(key, run.version(&record)?.as_ref()).await?;
        }
        let before = engine.model().copy(&record)?;
        run.run(trace, &mut record).await?;
        bulk_ran(engine, run, &before, &record).await?;
        Ok(true)
    })
}

// Dispatches `BulkActionRan` with what the run changed in `record`, which was `before`, and keeps the version that the
// run left `record` at, inside its transaction, for an undoable run's undo.
async fn bulk_ran(
    engine: &dyn ResourceEngine,
    run: &dyn BulkRuns,
    before: &ErasedRecord<'_>,
    record: &ErasedRecord<'_>,
) -> laravel::Result<()> {
    let (panel, actor, origin) = run.written_by()?;
    let (slug, key) = (engine.slug(), engine.model().key_of(record)?);
    keep_version(slug, &key, || run.version(record))?;
    dispatch_write(BulkActionRan {
        panel,
        resource: slug.to_owned(),
        key,
        actor,
        origin,
        action: run.name().to_owned(),
        changes: run.changes(before, record)?,
    })
    .await
}
