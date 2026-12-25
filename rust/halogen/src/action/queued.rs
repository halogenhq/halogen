// A `Queueable` can't be generic, so the database notifications' derive generates the job and the callback in the host
// crate, over its user model. Each job authorizes its records again.

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use laravel::auth::Authenticatable;
use laravel::cache;
use laravel::inertia::{LiveChannel, LiveListener};
use laravel::queue::{self, Batch, BatchId};
use laravel::task;
use laravel::workflow::RunId;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use tokio::time::Instant;

use super::definition::ActionSpec;
use super::run::RunInput;
use super::{BulkOutcome, BulkRecord, RecordOutcome};
use crate::broadcast::gathered;
use crate::cache_lock::locked;
use crate::form::has_uploads;
use crate::hash::cache_key;
use crate::i18n::Label;
use crate::panel::AnyPanel;
use crate::relation_manager::{Managed, reach};
use crate::schema::{self, RunState, RunStatus, Status};
use crate::workplace::Workplace;
use crate::{ActionResult, Notification, PanelUser, Resource};

/// How long an in-request bulk run goes on before it stops between two records, well within the
/// timeout that a proxy commonly gives a request. The records that it didn't get to are counted as
/// not attempted, and its toast says so. A queued run has no such budget.
pub const IN_REQUEST_BUDGET: Duration = Duration::from_secs(20);

/// The most records that a queued bulk action runs on at once, in place of the table's
/// [`max_selectable_records`](crate::table::Table::max_selectable_records), which caps a run during
/// the request: each job runs one chunk of them, and the batch's callback keeps their keys.
pub const MAX_QUEUED_RECORDS: u64 = 100_000;

const PROGRESS_EVENT: &str = "halogen.queued-run";

const RUNNING: &str = "halogen.queued";

pub(crate) const LIFETIME: Duration = Duration::from_secs(24 * 60 * 60);

// The frameworks' own default for a job.
pub(crate) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

/// How long a queued run's job may run as the queue sees it: past the day that the longest
/// [`timeout`](super::ActionDefinition::timeout) allows, which Halogen holds each run to itself.
pub const RUN_TIMEOUT: Duration = Duration::from_secs(24 * 60 * 60 + 60);

/// The jobs of the queued actions' runs, which `#[derive(halogen::DatabaseNotificationStore)]`
/// generates beside the panel's store of notifications, in the host crate, where the user is the
/// application's own model: the queue stores it by its key and reads it again when the job runs.
/// `halogen::testing` runs them one at a time
/// ([`AssertsQueuedActions::queued_run`](crate::testing::AssertsQueuedActions::queued_run)).
pub trait QueuedActions {
    /// A job of a queued run: one chunk of its records, or the whole run of an action on no record.
    type Job: laravel::queue::Job + Clone;
    /// The batch's `finally` callback, which notifies the user who ran the action.
    type Finished: laravel::queue::Callback + Clone;
}

/// Queues `run`, a queued action's run that the request checked, as a batch of the panel's
/// notification store's jobs, follows it among `user`'s runs, and answers the batch's ID.
///
/// # Errors
///
/// Fails with a `409` while another run of an action that runs
/// [without overlapping](super::ActionDefinition::without_overlapping) goes on, and when the panel
/// keeps no database notifications, which the boot refuses for a queued action, or the batch can't
/// be dispatched.
pub(crate) async fn dispatch<U: PanelUser>(user: &U, run: QueuedRun) -> laravel::Result<BatchId> {
    let user = user.clone();
    // A task of its own, since a request that is dropped halfway would leave the run's lock held.
    task::spawn(async move {
        let panel = crate::panel::current::<U>().await?;
        let store = panel
            .notifications
            .database
            .as_ref()
            .ok_or_else(|| laravel::Error::msg(NO_STORE))?;
        let run = run.claim(&panel).await?;
        let batch = match store.queue_run(&user, run.clone()).await {
            Ok(batch) => batch,
            Err(error) => {
                run.release().await?;
                return Err(error);
            }
        };
        follow_run(&user, &run, batch).await?;
        Ok(batch)
    })
    .await?
}

/// What an action's definition says of its queued runs' jobs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct RunOptions {
    pub(crate) queue: Option<String>,
    pub(crate) timeout: Option<Duration>,
    pub(crate) without_overlapping: bool,
    // The lock that a run without overlapping holds until its batch's callback.
    #[serde(default)]
    pub(crate) lock: Option<(String, String)>,
}

const NO_STORE: &str = "a queued action runs as jobs of the panel's database notifications, which tell \
                                   its user how it went: add `database_notifications` to the panel";

// A resource's run: a bulk action's chunks and titles are its own.
pub(crate) async fn queue<U: PanelUser>(
    user: &U,
    run: QueuedRun,
    toolbar_actions: &super::BulkActionsSpec<U>,
) -> laravel::Result<BatchId> {
    let run = match run.kind() {
        QueuedKind::Bulk => toolbar_actions.find(run.action())?.plan(run),
        _ => run,
    };
    dispatch(user, run).await
}

/// What a queued run runs on: one record, the selected records of a bulk action, or no record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QueuedKind {
    /// A record action, on the record of the run's one key, with the version that the page showed.
    Record {
        /// The record's version as the page showed it, for an action that requires it.
        version: Option<String>,
    },
    /// A bulk action or a bulk collection action, on the run's keys.
    Bulk,
    /// An action of a resource's list on no record, such as one of its header.
    RecordLess,
    /// An action of a page's header, on no record: the run's resource is the page's slug.
    Page,
}

/// A queued run of an action, which its jobs and its callback carry: the action, the user who ran
/// it, the records it runs on, frozen when it was queued, and the input that the request validated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueuedRun {
    id: String,
    resource: String,
    action: String,
    label: String,
    owner: String,
    kind: QueuedKind,
    keys: Vec<String>,
    versions: BTreeMap<String, String>,
    input: Map<String, Value>,
    chunk: usize,
    success_title: Option<String>,
    failure_title: Option<String>,
    #[serde(default)]
    workplace: Workplace,
    #[serde(default)]
    manager: Option<Managed>,
    #[serde(default)]
    withholds_titles: bool,
    #[serde(default)]
    names_viewed: bool,
    #[serde(default)]
    options: RunOptions,
}

impl QueuedRun {
    pub(crate) fn record_less<U: Authenticatable>(
        user: &U,
        (resource, action, label): (&str, &str, &str),
        input: Map<String, Value>,
    ) -> Self {
        Self::new(
            user,
            (resource, action, label),
            QueuedKind::RecordLess,
            Vec::new(),
            input,
        )
    }

    pub(crate) fn page<U: Authenticatable>(
        user: &U,
        (page, action, label): (&str, &str, &str),
        input: Map<String, Value>,
    ) -> Self {
        Self::new(user, (page, action, label), QueuedKind::Page, Vec::new(), input)
    }

    pub(crate) fn options(self, options: RunOptions) -> Self {
        Self { options, ..self }
    }

    /// The queue that the action names for its runs, such as `backups`, or none for the default.
    pub fn queue(&self) -> Option<&str> {
        self.options.queue.as_deref()
    }

    fn lock_name(&self) -> String {
        cache_key("halogen.queued-run.lock", &[&self.workplace.name(), &self.batch_name()])
    }

    // One lock per panel, tenant and action, which expires with the run should its callback never run.
    async fn claim<U: PanelUser>(mut self, panel: &AnyPanel<U>) -> laravel::Result<Self> {
        if !self.options.without_overlapping {
            return Ok(self);
        }
        let name = self.lock_name();
        let lock = cache::lock(&name, LIFETIME)?;
        if !lock.acquire().await? {
            return Err(laravel::abort_with(
                409,
                panel.trans("actions.queued.overlapping", &[("label", &self.label)]),
            ));
        }
        self.options.lock = Some((name, lock.owner().to_owned()));
        Ok(self)
    }

    async fn release(&self) -> laravel::Result<()> {
        if let Some((name, owner)) = &self.options.lock {
            cache::restore_lock(name, owner)?.release().await?;
        }
        Ok(())
    }

    pub(crate) fn record<U: Authenticatable>(
        user: &U,
        (resource, action, label): (&str, &str, &str),
        key: String,
        version: Option<String>,
        input: Map<String, Value>,
    ) -> Self {
        Self::new(
            user,
            (resource, action, label),
            QueuedKind::Record { version },
            vec![key],
            input,
        )
    }

    pub(crate) fn bulk<U: Authenticatable>(
        user: &U,
        (resource, action, label): (&str, &str, &str),
        keys: Vec<String>,
        versions: BTreeMap<String, String>,
        input: Map<String, Value>,
    ) -> Self {
        let run = Self::new(user, (resource, action, label), QueuedKind::Bulk, keys, input);
        Self { versions, ..run }
    }

    fn new<U: Authenticatable>(
        user: &U,
        (resource, action, label): (&str, &str, &str),
        kind: QueuedKind,
        keys: Vec<String>,
        input: Map<String, Value>,
    ) -> Self {
        Self {
            id: laravel::str::ulid().to_string(),
            resource: resource.to_owned(),
            action: action.to_owned(),
            label: label.to_owned(),
            owner: crate::export::owner(user),
            kind,
            keys,
            versions: BTreeMap::new(),
            input,
            chunk: usize::MAX,
            success_title: None,
            failure_title: None,
            workplace: Workplace::current(),
            manager: None,
            withholds_titles: false,
            names_viewed: false,
            options: RunOptions::default(),
        }
    }

    // A client of a resource that keeps fields out reads no title that a closure computed, though the user's own
    // notification still names the records.
    pub(crate) fn withholding_titles(self) -> Self {
        Self {
            withholds_titles: true,
            ..self
        }
    }

    // A program's run names only the records that its user may view.
    pub(crate) fn naming_viewed(self) -> Self {
        Self {
            names_viewed: true,
            ..self
        }
    }

    pub(crate) fn managed(self, owner: String, relation: String) -> Self {
        Self {
            manager: Some(Managed::new(&owner, &relation)),
            ..self
        }
    }

    pub(crate) fn planned(self, chunk: usize, success: Option<&Label>, failure: Option<&Label>) -> Self {
        Self {
            chunk: chunk.max(1),
            success_title: success.map(Label::text),
            failure_title: failure.map(Label::text),
            ..self
        }
    }

    /// The action's wire name, such as `unsubscribe-selected`.
    pub fn action(&self) -> &str {
        &self.action
    }

    /// What the run runs on.
    pub fn kind(&self) -> &QueuedKind {
        &self.kind
    }

    /// The route keys of the records that the run runs on, as they were when it was queued.
    pub fn keys(&self) -> &[String] {
        &self.keys
    }

    /// The name of the run's batch, `halogen.action.{resource}.{action}`, or
    /// `halogen.action.{resource}.{relation}.{action}` for a relation manager's, which
    /// `halogen::testing` asserts on.
    pub fn batch_name(&self) -> String {
        crate::export::batch_name("action", &self.resource, self.manager.as_ref(), Some(&self.action))
    }

    /// How many jobs run it: one for each chunk of its keys, and one for a run on none.
    pub fn chunks(&self) -> u64 {
        self.keys.len().div_ceil(self.chunk).max(1) as u64
    }

    /// The part of the run that the job `chunk` runs: its keys alone, with their versions, so that
    /// each job carries one chunk rather than the whole selection.
    pub fn chunk(&self, chunk: u64) -> Self {
        let keys = self.chunk_keys(chunk).to_vec();
        let versions = keys
            .iter()
            .filter_map(|key| self.versions.get(key).map(|version| (key.clone(), version.clone())))
            .collect();
        // Field by field, since a copy of the run for each of its jobs would hold every key as many times.
        Self {
            id: self.id.clone(),
            resource: self.resource.clone(),
            action: self.action.clone(),
            label: self.label.clone(),
            owner: self.owner.clone(),
            kind: self.kind.clone(),
            keys,
            versions,
            input: self.input.clone(),
            chunk: usize::MAX,
            success_title: self.success_title.clone(),
            failure_title: self.failure_title.clone(),
            workplace: self.workplace.clone(),
            manager: self.manager.clone(),
            withholds_titles: self.withholds_titles,
            names_viewed: self.names_viewed,
            options: self.options.clone(),
        }
    }

    fn chunk_keys(&self, chunk: u64) -> &[String] {
        let start = usize::try_from(chunk)
            .unwrap_or(usize::MAX)
            .saturating_mul(self.chunk)
            .min(self.keys.len());
        let end = start.saturating_add(self.chunk).min(self.keys.len());
        &self.keys[start..end]
    }

    fn outcome_key(&self, chunk: u64) -> String {
        format!("halogen.queued-run.{}.{chunk}", self.id)
    }
}

fn started_key(batch: &str) -> String {
    format!("halogen.queued-run.{batch}")
}

fn ended_key(run: &str) -> String {
    format!("halogen.queued-run.{run}.outcome")
}

/// The names of the [queued](super::ActionDefinition::queued) actions of `places`, each a list's
/// actions as the schema has them, whose runs tell their user how they went in a database
/// notification.
pub fn queued_actions(places: &[Vec<schema::ActionItem>]) -> Vec<String> {
    places
        .iter()
        .flatten()
        .flat_map(schema::ActionItem::actions)
        .filter(|action| action.queued)
        .map(|action| action.name.clone())
        .collect()
}

pub(super) fn assert_queueable(name: &str, definition: &ActionSpec) {
    if !definition.queued {
        assert!(
            definition.run.timeout.is_none() && !definition.run.without_overlapping,
            "the action `{name}` has a timeout or runs without overlapping, which only a run on the queue has: add \
             `queued()`",
        );
        return;
    }
    assert!(
        !definition.downloads && !definition.undoable && !definition.is_optimistic(),
        "the action `{name}` runs on the queue, after the request: it can't download a file, show its \
         outcome at once or offer an undo",
    );
    // A job has no session, which the uploads of a modal belong to.
    assert!(
        !definition.form.as_ref().is_some_and(has_uploads),
        "the action `{name}` runs on the queue, whose jobs have no session for the files that its modal uploads: \
         drop its `queued()` or its file fields",
    );
}

pub(crate) fn is_running() -> bool {
    laravel::context::Context::current().is_some() && laravel::context::get_hidden::<bool>(RUNNING) == Some(true)
}

/// The time an in-request bulk run may still take: none for a queued run's job.
pub struct TimeBudget(Option<(Instant, String)>);

impl std::fmt::Debug for TimeBudget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("TimeBudget").finish_non_exhaustive()
    }
}

impl TimeBudget {
    /// The budget of a run that starts now: [`IN_REQUEST_BUDGET`] during a request, and no limit in
    /// a queued run's job.
    ///
    /// # Errors
    ///
    /// Fails when the panel isn't registered.
    pub async fn start<U: PanelUser>() -> laravel::Result<Self> {
        if is_running() {
            return Ok(Self(None));
        }
        let panel = crate::panel::current::<U>().await?;
        let reason = panel.trans("actions.queued.out_of_time", &[]);
        Ok(Self(Some((Instant::now() + IN_REQUEST_BUDGET, reason))))
    }

    /// Whether the run has spent its budget, and stops before its next record.
    pub fn is_spent(&self) -> bool {
        self.0.as_ref().is_some_and(|(deadline, _)| Instant::now() >= *deadline)
    }

    /// The outcome of a record that the run didn't get to within its budget.
    pub fn not_attempted(&self) -> RecordOutcome {
        RecordOutcome::NotAttempted(self.0.as_ref().map(|(_, reason)| reason.clone()))
    }
}

#[derive(Serialize, Deserialize)]
struct Outcomes {
    records: Vec<schema::RecordOutcome>,
    toast: Option<schema::Notification>,
    // The record that a worker which died was running.
    #[serde(default)]
    running: Option<String>,
}

tokio::task_local! {
    static ENDED: Arc<Ended>;
}

// What a bulk job's run did with the records that it has ended, which a timeout and a worker that dies leave written.
struct Ended {
    cache_key: String,
    state: Mutex<EndedRecords>,
}

#[derive(Default)]
struct EndedRecords {
    // Whether the records that commit in one transaction are in it.
    together: bool,
    running: Option<String>,
    records: Vec<schema::RecordOutcome>,
}

impl Ended {
    fn state(&self) -> MutexGuard<'_, EndedRecords> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn keep(&self) {
        let outcomes = {
            let state = self.state();
            Outcomes {
                records: state.records.clone(),
                toast: None,
                running: state.running.clone(),
            }
        };
        if let Err(error) = cache::put(&self.cache_key, outcomes, LIFETIME).await {
            laravel::report(error);
        }
    }
}

// Before the run of a queued action writes the record `key` alone, which keeps the records that ended before it.
pub(crate) fn record_started(key: &str) -> impl Future<Output = ()> + Send + use<> {
    let ended = ENDED.try_with(Arc::clone).ok();
    if let Some(ended) = &ended {
        ended.state().running = Some(key.to_owned());
    }
    keep(ended)
}

// Before the transaction of a run that writes its records together.
pub(crate) fn records_started() {
    let _ = ENDED.try_with(|ended| ended.state().together = true);
}

pub(crate) fn record_ended(outcome: &BulkOutcome, key: &str) {
    let _ = ENDED.try_with(|ended| {
        let mut state = ended.state();
        state.running = None;
        state.records.extend(
            outcome
                .records()
                .iter()
                .find(|record| record.key == key)
                .map(BulkRecord::to_schema),
        );
    });
}

// Once the transaction of a run that writes its records together has settled. An outcome isn't `Sync`, so no future holds
// it.
pub(crate) fn records_ended(outcome: &BulkOutcome) -> impl Future<Output = ()> + Send + use<> {
    let ended = ENDED.try_with(Arc::clone).ok();
    if let Some(ended) = &ended {
        ended.state().records = outcome.to_schema();
    }
    keep(ended)
}

async fn keep(ended: Option<Arc<Ended>>) {
    if let Some(ended) = ended {
        ended.keep().await;
    }
}

/// Runs `run`, the part of a queued run that the job `chunk` runs (see [`QueuedRun::chunk`]), as
/// `user` under the panel and the tenant of the request that ran the action, once the panel's
/// access rule still lets them in and they still belong to the tenant, through the same path as a
/// run during the request, and keeps what it did with each record for the run's notification. A
/// record that fails or is skipped is counted, not an error of the job. A relation manager's run
/// binds the manager to its owner again, as the owner's edit page does.
///
/// # Errors
///
/// Fails when the user lost access to the panel, the tenant or the manager's owner, the resource,
/// the manager or the action is gone, or the cache can't keep the outcomes.
pub async fn run_chunk<U: PanelUser>(user: &U, run: &QueuedRun, chunk: u64) -> laravel::Result<()> {
    let panel = run.workplace.authorize(user).await?;
    laravel::context::add_hidden(RUNNING, true);
    laravel::context::add_hidden(crate::activity_log::BATCH, run.id.clone());
    // laravel-rust sets a job's timeout by its type alone (laravel/rust-framework#1292), so each run keeps its action's.
    let timeout = run.options.timeout.unwrap_or(DEFAULT_TIMEOUT);
    let ended = Arc::new(Ended {
        cache_key: run.outcome_key(chunk),
        state: Mutex::default(),
    });
    let running = ENDED.scope(Arc::clone(&ended), outcomes_of(&panel, user, run));
    let ran = tokio::time::timeout(timeout, running).await;
    let timed_out = ran.is_err();
    let outcomes = match ran {
        Ok(outcomes) => outcomes?,
        Err(_) => Outcomes::out_of_time(&panel, run, &ended.state()),
    };
    cache::put(&run.outcome_key(chunk), outcomes, LIFETIME).await?;
    progressed(&panel, user, &run.id).await;
    if timed_out {
        return Err(laravel::Error::msg(format!(
            "the queued run of `{}` ran longer than its timeout of {timeout:?}",
            run.action
        )));
    }
    Ok(())
}

async fn outcomes_of<U: PanelUser>(panel: &AnyPanel<U>, user: &U, run: &QueuedRun) -> laravel::Result<Outcomes> {
    if run.kind == QueuedKind::Page {
        let (_, toast) = ran_once(panel, run_on_page(panel, user, run).await)?;
        return Ok(Outcomes {
            records: Vec::new(),
            toast: toast.map(Into::into),
            running: None,
        });
    }
    let resource = reach(panel, user, &run.resource, run.manager.as_ref()).await?;
    let resource: &dyn Resource<U> = &*resource;
    run_on_resource(panel, user, resource, run, &run.kind).await
}

impl Outcomes {
    // The job's run holds its chunk's keys alone. Those that ended keep their outcome, and the record that was running
    // failed, or all of them in the transaction of a run that writes them together. A toast says that a run on no record
    // or on one didn't finish.
    fn out_of_time<U: PanelUser>(panel: &AnyPanel<U>, run: &QueuedRun, ended: &EndedRecords) -> Self {
        let out_of_time = panel.trans("actions.queued.out_of_time", &[]);
        let records = run
            .keys
            .iter()
            .map(|key| {
                if let Some(record) = ended.records.iter().find(|record| record.key == *key) {
                    return record.clone();
                }
                let is_not_attempted =
                    run.kind == QueuedKind::Bulk && !ended.together && ended.running.as_ref() != Some(key);
                schema::RecordOutcome {
                    key: key.clone(),
                    title: None,
                    outcome: if is_not_attempted {
                        schema::Outcome::NotAttempted
                    } else {
                        schema::Outcome::Failed
                    },
                    reason: Some(out_of_time.clone()),
                }
            })
            .collect();
        let toast = (run.kind != QueuedKind::Bulk).then(|| {
            Notification::new(panel.trans("actions.queued.not_finished", &[("label", &run.label)]))
                .body(out_of_time)
                .status(Status::Danger)
                .into()
        });
        Self {
            records,
            toast,
            running: None,
        }
    }
}

async fn run_on_resource<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    run: &QueuedRun,
    kind: &QueuedKind,
) -> laravel::Result<Outcomes> {
    let keys = &run.keys;
    let actions = resource.actions();
    Ok(match kind {
        QueuedKind::Bulk => {
            let versions = run.versions.clone();
            let input = RunInput::new(run.input.clone()).naming_viewed(run.names_viewed);
            let mut outcome = gathered(actions.run_bulk_action(user, &run.action, keys, versions, input)).await?;
            Outcomes {
                records: outcome.to_schema(),
                toast: outcome
                    .result
                    .take()
                    .and_then(|result| result.toast(panel))
                    .map(Into::into),
                running: None,
            }
        }
        QueuedKind::Record { version } => {
            let key = keys.first().cloned().unwrap_or_default();
            let related = panel.related_resources(resource);
            let input = RunInput::new(run.input.clone());
            let ran = actions
                .run_action(user, &key, &run.action, input, version.as_deref(), &related)
                .await;
            let (outcome, toast) = ran_once(panel, ran)?;
            Outcomes {
                records: vec![schema::RecordOutcome {
                    key,
                    title: None,
                    outcome: outcome.outcome(),
                    reason: outcome.reason().map(str::to_owned),
                }],
                toast: toast.map(Into::into),
                running: None,
            }
        }
        QueuedKind::RecordLess | QueuedKind::Page => {
            let ran = actions
                .run_record_less_action(user, &run.action, RunInput::new(run.input.clone()))
                .await;
            let (_, toast) = ran_once(panel, ran)?;
            Outcomes {
                records: Vec::new(),
                toast: toast.map(Into::into),
                running: None,
            }
        }
    })
}

// The page checks again that the user may open it, as the request did.
async fn run_on_page<U: PanelUser>(panel: &AnyPanel<U>, user: &U, run: &QueuedRun) -> laravel::Result<ActionResult> {
    let page = panel
        .pages
        .iter()
        .find(|page| page.slug() == run.resource)
        .ok_or_else(|| laravel::abort(404))?;
    page.authorize(user).await?.authorize()?;
    let transactions = panel.writes.database_transactions;
    page.run_header_action(user, &run.action, run.input.clone(), transactions)
        .await
}

// A refusal is the run's outcome, as its toast during the request would say.
fn ran_once<U: PanelUser>(
    panel: &AnyPanel<U>,
    ran: laravel::Result<ActionResult>,
) -> laravel::Result<(RecordOutcome, Option<Notification>)> {
    match ran {
        Ok(result) => Ok((RecordOutcome::Succeeded, result.toast(panel))),
        Err(error) if error.status().is_client_error() => {
            let message = laravel::errors::public_message(&error);
            Ok((
                RecordOutcome::Failed(Some(message.clone())),
                Some(Notification::new(message).status(Status::Danger)),
            ))
        }
        Err(error) => Err(error),
    }
}

/// The notification that sums up `run` once `batch`'s jobs have run, or it was cancelled: the
/// toast of an action on one record or on none, the one that a collection action's `handle` returned,
/// and otherwise a bulk action's count of what it did with the selected records, grouped by reason, as
/// the toast of a run during the request words it. The
/// records of a job that didn't run, because the user cancelled the run or the job failed, weren't
/// attempted. It lets the next run of an action without overlapping start.
///
/// # Errors
///
/// Fails when the panel isn't registered or the cache can't be read or written.
pub async fn finish_run<U: PanelUser>(user: &U, run: &QueuedRun, batch: &Batch) -> laravel::Result<Notification> {
    run.workplace.enter();
    let panel = crate::panel::current::<U>().await?;
    let mut outcome = BulkOutcome::new(&run.keys);
    let (mut toast, mut missing) = (None, false);
    let not_run = if batch.is_cancelled() {
        panel.trans("actions.queued.cancelled", &[])
    } else {
        panel.trans("actions.queued.not_run", &[])
    };
    for chunk in 0..run.chunks() {
        let outcomes: Option<Outcomes> = cache::pull(&run.outcome_key(chunk)).await?;
        let Some(outcomes) = outcomes else {
            missing = true;
            for key in run.chunk_keys(chunk) {
                outcome.set(key, None, RecordOutcome::NotAttempted(Some(not_run.clone())));
            }
            continue;
        };
        // A worker that died left the outcomes of the records that ended.
        let ended: HashSet<&str> = outcomes.records.iter().map(|record| record.key.as_str()).collect();
        let reason = if batch.is_cancelled() {
            not_run.clone()
        } else {
            panel.trans("actions.queued.out_of_time", &[])
        };
        for key in run.chunk_keys(chunk).iter().filter(|key| !ended.contains(key.as_str())) {
            let left = if outcomes.running.as_ref() == Some(key) {
                RecordOutcome::Failed(Some(panel.trans("actions.queued.out_of_time", &[])))
            } else {
                RecordOutcome::NotAttempted(Some(reason.clone()))
            };
            outcome.set(key, None, left);
        }
        for record in outcomes.records {
            outcome.set(&record.key, record.title, record_outcome(record.outcome, record.reason));
        }
        toast = toast.or(outcomes.toast);
    }
    progressed(&panel, user, &run.id).await;
    let mut ended = outcome.to_schema();
    if run.withholds_titles {
        for record in &mut ended {
            record.title = None;
        }
    }
    cache::put(&ended_key(&run.id), ended, LIFETIME).await?;
    let notification = match (&run.kind, toast) {
        (_, Some(toast)) => notification_of(toast),
        (QueuedKind::Record { .. } | QueuedKind::RecordLess | QueuedKind::Page, None) if missing => {
            Notification::new(panel.trans("actions.queued.not_finished", &[("label", &run.label)]))
                .body(not_run)
                .status(Status::Danger)
        }
        // An action that ran without a toast of its own.
        (QueuedKind::Record { .. } | QueuedKind::RecordLess | QueuedKind::Page, None) => {
            Notification::new(panel.trans("actions.queued.finished", &[("label", &run.label)])).status(Status::Success)
        }
        (QueuedKind::Bulk, _) => {
            outcome.titles.success = run.success_title.clone().map(Label::from);
            outcome.titles.failure = run.failure_title.clone().map(Label::from);
            outcome.summary(&panel, &run.action, &run.label)
        }
    };
    run.release().await?;
    Ok(notification)
}

fn record_outcome(outcome: schema::Outcome, reason: Option<String>) -> RecordOutcome {
    match outcome {
        schema::Outcome::Succeeded => RecordOutcome::Succeeded,
        schema::Outcome::Rejected => RecordOutcome::Rejected(reason),
        schema::Outcome::Failed => RecordOutcome::Failed(reason),
        schema::Outcome::NotAttempted => RecordOutcome::NotAttempted(reason),
    }
}

fn notification_of(toast: schema::Notification) -> Notification {
    let notification = Notification::new(toast.title).status(toast.status);
    match toast.body {
        Some(body) => notification.body(body),
        None => notification,
    }
}

// Progress is a hint: the run's notification tells its outcome, so a failed broadcast doesn't fail the job.
pub(crate) async fn progressed<U: PanelUser>(panel: &AnyPanel<U>, user: &U, id: &str) {
    if !crate::broadcast::is_connected(panel) {
        return;
    }
    let Ok(key) = serde_json::to_value(user.auth_id()) else {
        return;
    };
    let sent = laravel::broadcast::private(crate::broadcast::user_channel::<U>(&key).await)
        .send(PROGRESS_EVENT, json!({ "id": id }))
        .await;
    if let Err(error) = sent {
        tracing::warn!(%error, "a queued run's progress wasn't broadcast");
    }
}

#[derive(Serialize, Deserialize)]
struct Started {
    batch: BatchId,
    run: String,
    owner: String,
    workplace: String,
    action: String,
}

// No other user, panel or tenant finds the run.
pub(crate) async fn find_run<U: Authenticatable>(user: &U, id: &str) -> laravel::Result<Option<RunStatus>> {
    let Some(started) = cache::get::<Started>(&started_key(id)).await? else {
        return Ok(None);
    };
    if started.owner != crate::export::owner(user) || started.workplace != Workplace::current().key() {
        return Ok(None);
    }
    let records: Option<Vec<schema::RecordOutcome>> = cache::get(&ended_key(&started.run)).await?;
    let batch = queue::find_batch(started.batch).await?;
    let is_cancelled = batch.as_ref().is_some_and(Batch::is_cancelled);
    let (status, progress) = match (&records, &batch) {
        (Some(_), _) | (None, None) if is_cancelled => (RunState::Cancelled, 100),
        (Some(_), _) | (None, None) => (RunState::Finished, 100),
        (None, Some(batch)) if batch.is_cancelled() => (RunState::Cancelled, batch.progress()),
        (None, Some(batch)) => (RunState::Queued, batch.progress()),
    };
    Ok(Some(RunStatus {
        id: id.to_owned(),
        action: started.action,
        status,
        progress,
        records,
    }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Followed {
    #[serde(flatten)]
    source: Source,
    label: String,
    records: u64,
    // An import's "Try again", under the panel and the tenant it started in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    retry: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
enum Source {
    Batch { batch: BatchId },
    Import { import: String, run: RunId },
}

impl Followed {
    fn id(&self) -> String {
        match &self.source {
            Source::Batch { batch } => batch.to_string(),
            Source::Import { import, .. } => import.clone(),
        }
    }
}

async fn runs_key<U: Authenticatable>(user: &U) -> String {
    let owner = crate::export::owner(user);
    let key = crate::export::owner_key(&owner);
    match crate::panel::user_type::<U>().await {
        Some(user_type) => cache_key("halogen.queued-runs", &[&user_type, &key]),
        None => cache_key("halogen.queued-runs", &[&key]),
    }
}

const RUNS_LOCK_SECONDS: i64 = 5;

// Behind a lock, so that the runs that two tabs change at once are all kept.
async fn change_runs<T, F, Fut>(key: &str, change: F) -> laravel::Result<T>
where
    F: FnOnce(Vec<Followed>) -> Fut,
    Fut: Future<Output = laravel::Result<(Vec<Followed>, T)>>,
{
    locked(&format!("{key}:lock"), RUNS_LOCK_SECONDS, || async move {
        let (runs, changed) = change(cache::get(key).await?.unwrap_or_default()).await?;
        if runs.is_empty() {
            cache::forget(key).await?;
        } else {
            cache::put(key, runs, LIFETIME).await?;
        }
        Ok(changed)
    })
    .await
}

// An import that its user tries again before a page showed that it stopped is followed already.
async fn follow<U: Authenticatable>(user: &U, followed: Followed) -> laravel::Result<()> {
    change_runs(&runs_key(user).await, |mut runs| async move {
        runs.retain(|run| run.source != followed.source);
        runs.push(followed);
        Ok((runs, ()))
    })
    .await
}

// Among the runs of `user` that the panel's pages show.
pub(crate) async fn follow_run<U: Authenticatable>(user: &U, run: &QueuedRun, batch: BatchId) -> laravel::Result<()> {
    let started = Started {
        batch,
        run: run.id.clone(),
        owner: crate::export::owner(user),
        workplace: run.workplace.key(),
        action: run.action.clone(),
    };
    cache::put(&started_key(&batch.to_string()), started, LIFETIME).await?;
    let followed = Followed {
        source: Source::Batch { batch },
        label: run.label.clone(),
        records: run.keys.len() as u64,
        retry: None,
    };
    follow(user, followed).await
}

pub(crate) async fn follow_import<U: Authenticatable>(
    user: &U,
    import: &str,
    run: RunId,
    label: String,
    rows: u64,
    retry: String,
) -> laravel::Result<()> {
    let followed = Followed {
        source: Source::Import {
            import: import.to_owned(),
            run,
        },
        label,
        records: rows,
        retry: Some(retry),
    };
    follow(user, followed).await
}

struct Progress {
    progress: u8,
    is_finished: bool,
    is_cancelled: bool,
    is_failed: bool,
}

impl Followed {
    async fn progress(&self) -> laravel::Result<Option<Progress>> {
        Ok(match &self.source {
            Source::Batch { batch } => queue::find_batch(*batch).await?.map(|batch| Progress {
                progress: batch.progress(),
                is_finished: batch.is_finished(),
                is_cancelled: batch.is_cancelled(),
                is_failed: false,
            }),
            Source::Import { import, run } => {
                crate::import::progress(import, *run, self.records)
                    .await?
                    .map(|(progress, status)| Progress {
                        progress,
                        is_finished: status == laravel::workflow::Status::Completed,
                        // A run that failed stopped as a cancelled one did, which its notification says.
                        is_cancelled: matches!(
                            status,
                            laravel::workflow::Status::Cancelled | laravel::workflow::Status::Failed
                        ),
                        is_failed: status == laravel::workflow::Status::Failed,
                    })
            }
        })
    }
}

pub(crate) async fn runs<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<Vec<schema::props::QueuedRun>> {
    let key = runs_key(user).await;
    if !cache::has(&key).await? {
        return Ok(Vec::new());
    }
    // Read under the lock, so that a run which ended and which its user tries again meanwhile stays.
    change_runs(&key, |runs| async move {
        let mut shown = Vec::with_capacity(runs.len());
        let mut going = Vec::with_capacity(runs.len());
        for run in runs {
            let Some(progress) = run.progress().await? else {
                continue;
            };
            let id = run.id();
            shown.push(schema::props::QueuedRun {
                cancel_url: panel.url(&format!("/queued-runs/{id}")),
                id,
                label: run.label.clone(),
                records: run.records,
                progress: progress.progress,
                is_finished: progress.is_finished,
                is_cancelled: progress.is_cancelled,
                retry_url: run.retry.clone().filter(|_| progress.is_failed),
            });
            if !progress.is_finished && !progress.is_cancelled {
                going.push(run);
            }
        }
        Ok((going, shown))
    })
    .await
}

pub(crate) async fn runs_listener<U: 'static>(user: &Value) -> LiveListener {
    LiveListener::new(
        LiveChannel::private(crate::broadcast::user_channel::<U>(user).await),
        [PROGRESS_EVENT],
    )
}

pub(crate) async fn cancel<U: PanelUser>(user: &U, id: &str) -> laravel::Result<()> {
    let followed: Vec<Followed> = cache::get(&runs_key(user).await).await?.unwrap_or_default();
    let run = followed
        .into_iter()
        .find(|run| run.id() == id)
        .ok_or_else(|| laravel::abort(404))?;
    match run.source {
        Source::Batch { batch } => queue::cancel_batch(batch).await,
        Source::Import { import, run } => crate::import::cancel::<U>(&import, run).await,
    }
}

#[cfg(test)]
mod tests {
    use laravel::prelude::*;
    use tokio::sync::Notify;

    use super::*;
    use crate::cache_lock::tests::Remote;
    use crate::renderer::fixture::Fixture;
    use crate::store::DatabaseNotificationStore;
    use crate::testing::FixtureUser;
    use crate::{DatabaseNotificationPage, NotifiableKey};

    fn run(keys: usize) -> QueuedRun {
        QueuedRun {
            id: "01J".into(),
            resource: "subscribers".into(),
            action: "unsubscribe-selected".into(),
            label: "Unsubscribe".into(),
            owner: "31".into(),
            kind: QueuedKind::Bulk,
            keys: (0..keys).map(|key| key.to_string()).collect(),
            versions: BTreeMap::new(),
            input: Map::new(),
            chunk: usize::MAX,
            success_title: None,
            failure_title: None,
            workplace: Workplace::default(),
            manager: None,
            withholds_titles: false,
            names_viewed: false,
            options: RunOptions::default(),
        }
    }

    #[test]
    fn a_bulk_run_splits_its_frozen_keys_into_chunks_of_one_job_each() {
        let planned = run(250).planned(100, None, None);
        assert_eq!(planned.chunks(), 3);
        assert_eq!(planned.chunk_keys(0).len(), 100);
        assert_eq!(planned.chunk_keys(2), &planned.keys()[200..]);
        assert_eq!(planned.chunk_keys(3), &[] as &[String]);
        let versioned = QueuedRun {
            versions: [("7", "a"), ("240", "b")]
                .map(|(key, version)| (key.into(), version.into()))
                .into(),
            ..planned
                .clone()
                .managed("42".into(), "subscriptions".into())
                .withholding_titles()
        };
        let last = QueuedRun {
            keys: versioned.keys()[200..].to_vec(),
            versions: [("240".to_owned(), "b".to_owned())].into(),
            chunk: usize::MAX,
            ..versioned.clone()
        };
        assert_eq!(
            versioned.chunk(2),
            last,
            "a job has its own keys, their versions and the rest of the run"
        );
        assert_eq!(planned.batch_name(), "halogen.action.subscribers.unsubscribe-selected");
    }

    #[test]
    fn a_run_out_of_time_before_its_first_record_attempted_none() {
        let panel = crate::Panel::new(crate::any_user::<FixtureUser>).erased();
        let outcomes = |kind: QueuedKind, ended: &EndedRecords| {
            let run = QueuedRun { kind, ..run(2) };
            let ended = Outcomes::out_of_time(&panel, &run, ended).records;
            ended.into_iter().map(|record| record.outcome).collect::<Vec<_>>()
        };
        let (failed, left) = (schema::Outcome::Failed, schema::Outcome::NotAttempted);
        assert_eq!(outcomes(QueuedKind::Bulk, &EndedRecords::default()), [left, left]);
        let second = EndedRecords {
            running: Some("1".into()),
            ..EndedRecords::default()
        };
        assert_eq!(outcomes(QueuedKind::Bulk, &second), [left, failed]);
        let together = EndedRecords {
            together: true,
            ..EndedRecords::default()
        };
        assert_eq!(outcomes(QueuedKind::Bulk, &together), [failed, failed]);
        let on_a_record = QueuedKind::Record { version: None };
        assert_eq!(outcomes(on_a_record, &EndedRecords::default()), [failed, failed]);
    }

    #[test]
    fn a_managers_run_names_its_batch_by_the_owners_resource_and_the_relation() {
        let managed = run(3).managed("42".into(), "subscriptions".into());
        assert_eq!(
            managed.batch_name(),
            "halogen.action.subscribers.subscriptions.unsubscribe-selected"
        );
        let decoded: QueuedRun = serde_json::from_value(serde_json::to_value(&managed).unwrap()).unwrap();
        assert_eq!(decoded, managed, "a job carries the manager to bind it again");
    }

    #[test]
    fn a_run_without_a_manager_reads_as_a_resources() {
        let mut queued = serde_json::to_value(run(1)).unwrap();
        queued.as_object_mut().unwrap().remove("manager");
        let decoded: QueuedRun = serde_json::from_value(queued).unwrap();
        assert_eq!(decoded.batch_name(), "halogen.action.subscribers.unsubscribe-selected");
    }

    #[test]
    fn a_collection_runs_in_one_job_and_a_run_on_nothing_still_has_one() {
        assert_eq!(run(250).chunks(), 1, "a collection's run takes every record at once");
        assert_eq!(run(250).chunk_keys(0).len(), 250);
        assert_eq!(run(0).planned(100, None, None).chunks(), 1);
    }

    #[test]
    fn a_record_outcome_comes_back_with_its_reason() {
        assert_eq!(
            record_outcome(schema::Outcome::Rejected, Some("not yours".into())),
            RecordOutcome::Rejected(Some("not yours".into()))
        );
        assert_eq!(
            record_outcome(schema::Outcome::Succeeded, None),
            RecordOutcome::Succeeded
        );
    }

    #[test]
    fn a_spent_budget_leaves_the_rest_not_attempted() {
        let spent = TimeBudget(Some((Instant::now(), "out of time".into())));
        assert!(spent.is_spent());
        assert_eq!(
            spent.not_attempted(),
            RecordOutcome::NotAttempted(Some("out of time".into()))
        );
        assert!(!TimeBudget(None).is_spent(), "a queued run's job has no budget");
    }

    #[test]
    fn a_followed_run_reads_back_as_a_batch_or_an_import() {
        let uuid = "0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10";
        let batch: Followed =
            serde_json::from_value(json!({ "batch": uuid, "label": "Unsubscribe", "records": 3 })).unwrap();
        assert!(matches!(batch.source, Source::Batch { .. }));
        assert_eq!(batch.id(), uuid);
        let import = json!({ "import": "01JQ", "run": uuid, "label": "Import Subscribers", "records": 250 });
        let import: Followed = serde_json::from_value(import).unwrap();
        assert!(matches!(import.source, Source::Import { .. }));
        assert_eq!(import.id(), "01JQ", "an import is cancelled by its own ID");
    }

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    async fn an_import_that_is_tried_again_is_followed_once(_app: laravel::Application) -> laravel::Result<()> {
        let user = FixtureUser::new(31, "Linh");
        let first: RunId = "0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10".parse()?;
        let second: RunId = "0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a11".parse()?;
        for (import, run) in [("01JA", first), ("01JB", second), ("01JA", first)] {
            follow_import(&user, import, run, "Import Subscribers".into(), 150, "/retry".into()).await?;
        }

        let followed: Vec<Followed> = cache::get(&runs_key(&user).await).await?.unwrap_or_default();
        let ids: Vec<String> = followed.iter().map(Followed::id).collect();
        assert_eq!(ids, ["01JB", "01JA"]);
        Ok(())
    }

    static REACHED: Notify = Notify::const_new();

    #[laravel::model::model(table = "slow_notifications")]
    struct SlowNotification {
        id: i64,
    }

    impl DatabaseNotificationStore<FixtureUser> for SlowNotification {
        async fn queue_run(_user: &FixtureUser, _run: QueuedRun) -> laravel::Result<BatchId> {
            REACHED.notify_one();
            task::sleep(50.milliseconds()).await;
            Err(laravel::Error::msg("the queue is down"))
        }

        async fn store(_user: NotifiableKey, _notification: schema::Notification) -> laravel::Result<()> {
            Ok(())
        }

        async fn unread_count(_user: &FixtureUser) -> laravel::Result<u64> {
            Ok(0)
        }

        async fn page(_user: &FixtureUser, _per_page: u64, _cursor: &str) -> laravel::Result<DatabaseNotificationPage> {
            Err(laravel::abort(404))
        }

        async fn mark_as_read(_user: &FixtureUser, _id: &str) -> laravel::Result<()> {
            Ok(())
        }

        async fn mark_as_unread(_user: &FixtureUser, _id: &str) -> laravel::Result<()> {
            Ok(())
        }

        async fn remove(_user: &FixtureUser, _id: &str) -> laravel::Result<()> {
            Ok(())
        }

        async fn mark_all_as_read(_user: &FixtureUser) -> laravel::Result<()> {
            Ok(())
        }

        async fn clear(_user: &FixtureUser) -> laravel::Result<()> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn a_run_whose_request_is_dropped_goes_on_and_gives_its_lock_back() -> laravel::Result<()> {
        let remote = Remote::default();
        let panel = crate::Panel::new(crate::any_user::<FixtureUser>)
            .renderer::<Fixture>()
            .database_notifications::<SlowNotification>();
        let app = remote.serve(
            Application::configure()
                .for_testing(env!("CARGO_MANIFEST_DIR"))
                .with_providers(|providers| {
                    providers.add(panel);
                }),
        );
        let alone = |action: &str| QueuedRun {
            action: action.into(),
            options: RunOptions {
                without_overlapping: true,
                ..RunOptions::default()
            },
            ..run(1)
        };
        app.scope(async || {
            let user = FixtureUser::new(31, "Ada");
            let in_claim = alone("in-claim");
            task::select! {
                ran = dispatch(&user, in_claim.clone()) => panic!("the run ended: {ran:?}"),
                () = remote.asked.notified() => {}
            }
            let after_claim = remote.frees(&in_claim.lock_name()).await?;
            let is_queued = task::timeout(1.seconds(), REACHED.notified()).await.is_ok();

            let queueing = alone("queueing");
            task::select! {
                ran = dispatch(&user, queueing.clone()) => panic!("the run ended: {ran:?}"),
                () = REACHED.notified() => {}
            }
            let after_queueing = remote.frees(&queueing.lock_name()).await?;
            assert_eq!([after_claim, is_queued, after_queueing], [true; 3]);
            Ok(())
        })
        .await
    }
}
