//! Queued actions (P39): a record or bulk action whose definition is
//! [`queued`](super::ActionDefinition::queued) runs on the queue rather than during the request.
//!
//! The request validates the input, authorizes the run and counts it against the action's rate
//! limit, then dispatches a queue batch and answers at once. A record action runs as one job. A bulk
//! action freezes the selected keys, and each job runs one chunk of them, of
//! 100 records, through the same path as a run during the request: it
//! checks the panel's access rule, validates the input again and authorizes each record again, so a
//! record that the user may no longer run the action on is skipped. A bulk collection action's
//! `handle` takes every allowed record at once, so its run is one job over the re-authorized set.
//!
//! Each job keeps its records' outcomes in the cache, and the batch's `finally` callback sums them up
//! in a database notification to the user who ran the action, as the toast of a run during the
//! request would. A `Queueable` can't be generic, so `#[halogen::resource]` and
//! `#[halogen::relation_manager]` generate the job and the callback for each resource and manager in
//! the host crate, and [`QueuedActions`] names them for `halogen::testing`. A manager's job binds
//! the manager to its owner again as the owner's edit page does, so the owner's policy and the
//! related resource's both authorize the run again.
//!
//! The panel's pages show the user's runs that go on in the shared `queuedRuns` prop, from
//! `find_batch`, live on the user's channel in a panel that broadcasts, as each job tells it there,
//! and polled otherwise. `DELETE {panel}/queued-runs/{id}` cancels one with `cancel_batch`: the jobs
//! that haven't started are skipped, and the notification counts their records as not attempted.
//! The prop follows the user's imports too, each by its workflow's run and the rows that its jobs
//! wrote (see [`crate::import`]), and cancels one with `workflow::cancel`.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use laravel::auth::Authenticatable;
use laravel::cache;
use laravel::inertia::{LiveChannel, LiveListener};
use laravel::queue::{self, Batch, BatchId};
use laravel::time::ToSpan;
use laravel::workflow::RunId;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::{ActionDefinition, BulkOutcome, RecordOutcome};
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::panel::AnyPanel;
use crate::relation_manager::{Managed, reach};
use crate::schema::{self, Status};
use crate::workplace::Workplace;
use crate::{Notification, Resource};

/// How long an in-request bulk run goes on before it stops between two records, well within the
/// timeout that a proxy commonly gives a request. The records that it didn't get to are counted as
/// not attempted, and its toast says so. A queued run has no such budget.
pub const IN_REQUEST_BUDGET: Duration = Duration::from_secs(20);

/// The most records that a queued bulk action runs on at once, in place of the table's
/// [`max_selectable_records`](crate::table::Table::max_selectable_records), which caps a run during
/// the request: each job runs one chunk of them, and the batch's callback keeps their keys.
pub const MAX_QUEUED_RECORDS: u64 = 100_000;

/// The name that a queued run's progress arrives under, on the user's channel.
const PROGRESS_EVENT: &str = "halogen.queued-run";

/// The hidden context value that marks a queued run's job, which runs the action rather than queue it.
const RUNNING: &str = "halogen.queued";

/// How long the cache keeps a run's outcomes and the list of a user's runs.
const LIFETIME: Duration = Duration::from_secs(24 * 60 * 60);

/// The jobs of a resource's or a relation manager's queued actions, which `#[halogen::resource]` and
/// `#[halogen::relation_manager]` generate in the host crate and `halogen::testing` runs one at a time
/// ([`QueueAssertions::queued_run`](crate::testing::QueueAssertions::queued_run)).
pub trait QueuedActions {
    /// A job of a queued run: one chunk of its records.
    type Job: laravel::queue::Job + Clone;
    /// The batch's `finally` callback, which notifies the user who ran the action.
    type Finished: laravel::queue::Callback + Clone;
}

/// What a queued run runs on: one record, or the selected records of a bulk action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QueuedKind {
    /// A record action, on the record of the run's one key, with the version that the page showed.
    Record {
        /// The record's version as the page showed it, for an action that requires it.
        version: Option<String>,
    },
    /// A bulk action or a bulk collection action, on the run's keys.
    Bulk,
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
    /// How many keys each job runs on.
    chunk: usize,
    success_title: Option<String>,
    failure_title: Option<String>,
    /// The panel and the tenant of the request that ran the action, which the run's jobs and its
    /// callback enter.
    #[serde(default)]
    workplace: Workplace,
    /// The relation manager whose action it is, of a record of `resource`, for a run of a manager's.
    #[serde(default)]
    manager: Option<Managed>,
}

impl QueuedRun {
    /// A run of the record action `action`, labelled `label`, of the resource `resource`, on the
    /// record whose route key is `key`.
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

    /// A run of the bulk action `action` on the records whose route keys are `keys`, with the
    /// versions that the list showed of them.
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
        }
    }

    /// The run of an action of the relation manager of `relation` on the record of the resource
    /// whose route key is `owner`, the resource that the run names.
    pub(crate) fn managed(self, owner: String, relation: String) -> Self {
        Self {
            manager: Some(Managed::new(&owner, &relation)),
            ..self
        }
    }

    /// The run in chunks of `chunk` keys, with the titles of its notification.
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
        match &self.manager {
            Some(manager) => format!("{BATCH_PREFIX}{}.{}.{}", self.resource, manager.relation, self.action),
            None => format!("{BATCH_PREFIX}{}.{}", self.resource, self.action),
        }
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
        Self {
            keys,
            versions,
            chunk: usize::MAX,
            ..self.clone()
        }
    }

    /// The route keys of the job `chunk`'s records.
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

/// The cache key of what the run whose batch's ID is `batch` started as.
fn started_key(batch: &str) -> String {
    format!("halogen.queued-run.{batch}")
}

/// The cache key of what the run whose ID is `run`, its own rather than its batch's, did once its
/// batch ended.
fn ended_key(run: &str) -> String {
    format!("halogen.queued-run.{run}.outcome")
}

/// The start of the name of a queued run's batch.
pub(crate) const BATCH_PREFIX: &str = "halogen.action.";

/// The names of the [queued](ActionDefinition::queued) actions of `places`, each a list's actions as
/// the schema has them, whose runs tell their user how they went in a database notification.
pub fn queued_actions(places: &[Vec<schema::ActionItem>]) -> Vec<String> {
    places
        .iter()
        .flatten()
        .flat_map(schema::ActionItem::actions)
        .filter(|action| action.queued)
        .map(|action| action.name.clone())
        .collect()
}

/// Panics when `definition`, of the action `name`, is queued and also downloads, shows its outcome
/// at once or offers an undo, none of which a run that ends after the request can do.
pub(super) fn assert_queueable<M, I>(name: &str, definition: &ActionDefinition<M, I>) {
    if !definition.queued {
        return;
    }
    assert!(
        !definition.downloads && !definition.undoable && !definition.is_optimistic(),
        "the action `{name}` runs on the queue, after the request: it can't download a file, show its \
         outcome at once or offer an undo",
    );
}

/// Whether the current job runs a queued action, which then runs rather than queue it again.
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

/// What a job of a queued run did, which its callback sums up.
#[derive(Serialize, Deserialize)]
struct Outcomes {
    records: Vec<schema::RecordOutcome>,
    /// The toast of a record action's or a bulk collection action's own result.
    toast: Option<schema::Notification>,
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
    let resource = reach(&panel, user, &run.resource, run.manager.as_ref()).await?;
    let resource: &dyn Resource<U> = &*resource;
    let related = panel.related_resources(resource);
    let keys = &run.keys;
    let outcomes = match &run.kind {
        QueuedKind::Bulk => {
            let mut outcome = resource
                .actions()
                .run_bulk_action(
                    user,
                    &run.action,
                    keys,
                    run.versions.clone(),
                    run.input.clone(),
                    &related,
                    panel.writes.database_transactions,
                )
                .await?;
            Outcomes {
                records: outcome.to_schema().records,
                toast: outcome
                    .result
                    .take()
                    .and_then(|result| result.toast(&*panel))
                    .map(Into::into),
            }
        }
        QueuedKind::Record { version } => {
            let key = keys.first().cloned().unwrap_or_default();
            let ran = resource
                .actions()
                .run_action(
                    user,
                    &key,
                    &run.action,
                    run.input.clone(),
                    version.as_deref(),
                    &related,
                    panel.writes.database_transactions,
                )
                .await;
            let (outcome, toast) = match ran {
                Ok(result) => (RecordOutcome::Succeeded, result.toast(&*panel)),
                Err(error) if error.status().is_client_error() => (
                    RecordOutcome::Failed(Some(error.to_string())),
                    Some(Notification::new(error.to_string()).status(Status::Danger)),
                ),
                Err(error) => return Err(error),
            };
            Outcomes {
                records: vec![schema::RecordOutcome {
                    key,
                    title: None,
                    outcome: outcome.outcome(),
                    reason: outcome.reason().map(str::to_owned),
                }],
                toast: toast.map(Into::into),
            }
        }
    };
    cache::put(&run.outcome_key(chunk), outcomes, LIFETIME).await?;
    progressed(&panel, user, &run.id).await;
    Ok(())
}

/// The notification that sums up `run` once `batch`'s jobs have run, or it was cancelled: a record
/// action's own toast, and a bulk action's count of what it did with the selected records, grouped
/// by reason, as the toast of a run during the request words it. The records of a job that didn't
/// run, because the user cancelled the run or the job failed, weren't attempted.
///
/// # Errors
///
/// Fails when the panel isn't registered or the cache can't be read.
pub async fn finish_run<U: PanelUser>(user: &U, run: &QueuedRun, batch: &Batch) -> laravel::Result<Notification> {
    run.workplace.enter();
    let panel = crate::panel::current::<U>().await?;
    let mut outcome = BulkOutcome::new(&run.keys);
    let mut toast = None;
    let not_run = match batch.is_cancelled() {
        true => panel.trans("actions.queued.cancelled", &[]),
        false => panel.trans("actions.queued.not_run", &[]),
    };
    for chunk in 0..run.chunks() {
        let outcomes: Option<Outcomes> = cache::pull(&run.outcome_key(chunk)).await?;
        let Some(outcomes) = outcomes else {
            for key in run.chunk_keys(chunk) {
                outcome.set(key, None, RecordOutcome::NotAttempted(Some(not_run.clone())));
            }
            continue;
        };
        for record in outcomes.records {
            outcome.set(&record.key, record.title, record_outcome(record.outcome, record.reason));
        }
        toast = toast.or(outcomes.toast);
    }
    progressed(&panel, user, &run.id).await;
    let ended = outcome.to_schema().records;
    cache::put(&ended_key(&run.id), ended, LIFETIME).await?;
    let notification = match (&run.kind, toast) {
        (_, Some(toast)) if outcome.unprocessed() == 0 => notification_of(toast),
        (QueuedKind::Record { .. }, Some(toast)) => notification_of(toast),
        (QueuedKind::Record { .. }, None) => {
            Notification::new(panel.trans("actions.queued.not_finished", &[("label", &run.label)])).body(not_run)
        }
        (QueuedKind::Bulk, _) => {
            outcome.titles.success = run.success_title.clone().map(Label::from);
            outcome.titles.failure = run.failure_title.clone().map(Label::from);
            crate::http::handlers::bulk_action_runs::summary(&panel, &run.action, &run.label, &outcome)
        }
    };
    Ok(notification)
}

/// A record's outcome, as a job kept it.
fn record_outcome(outcome: schema::Outcome, reason: Option<String>) -> RecordOutcome {
    match outcome {
        schema::Outcome::Succeeded => RecordOutcome::Succeeded,
        schema::Outcome::Rejected => RecordOutcome::Rejected(reason),
        schema::Outcome::Failed => RecordOutcome::Failed(reason),
        schema::Outcome::NotAttempted => RecordOutcome::NotAttempted(reason),
    }
}

/// The notification of a job's toast.
fn notification_of(toast: schema::Notification) -> Notification {
    let notification = Notification::new(toast.title).status(toast.status);
    match toast.body {
        Some(body) => notification.body(body),
        None => notification,
    }
}

/// Tells the browsers of `user` that the run whose ID is `id`, a queued run's or an import's, went
/// on, in a panel that broadcasts, so that their `queuedRuns` prop reloads. Progress is a hint: the
/// run's notification tells its outcome, so a broadcast that fails doesn't fail the job.
pub(crate) async fn progressed<U: PanelUser>(panel: &AnyPanel<U>, user: &U, id: &str) {
    if !crate::broadcast::is_connected(panel) {
        return;
    }
    let Ok(key) = serde_json::to_value(user.auth_id()) else {
        return;
    };
    let sent = laravel::broadcast::private(crate::broadcast::user_channel(&key))
        .send(PROGRESS_EVENT, json!({ "id": id }))
        .await;
    if let Err(error) = sent {
        tracing::warn!(%error, "a queued run's progress wasn't broadcast");
    }
}

/// What a queued run started as, which its URL in the HTTP API reads: its batch, the user who ran it,
/// where, and the action.
#[derive(Serialize, Deserialize)]
struct Started {
    batch: BatchId,
    /// The run's own ID, which its outcome is kept under.
    run: String,
    owner: String,
    workplace: String,
    action: String,
}

/// How a queued run goes, as its starter reads it at its URL in the HTTP API.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct RunStatus {
    pub(crate) id: String,
    pub(crate) action: String,
    pub(crate) status: RunState,
    /// How far its jobs have gone, from 0 to 100.
    pub(crate) progress: u8,
    /// What it did with each record, once it ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) records: Option<Vec<schema::RecordOutcome>>,
}

/// Where a queued run is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum RunState {
    /// Its jobs go on, or wait for a worker.
    Queued,
    /// Every job ran.
    Finished,
    /// Its user cancelled it before every job ran.
    Cancelled,
}

/// How the run whose batch's ID is `id` goes, for `user`, who must be the one who ran it, in the panel and
/// the tenant of the current request: none for another user's run, one of another panel or tenant,
/// or one that the cache no longer keeps, a day after it started.
///
/// # Errors
///
/// Fails when the cache or the queue's batches can't be read.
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

/// A run of a user's that the `queuedRuns` prop follows.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Followed {
    #[serde(flatten)]
    source: Source,
    label: String,
    records: u64,
}

/// What a followed run's progress comes from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
enum Source {
    /// A queued action's batch.
    Batch { batch: BatchId },
    /// An import, by its ID, and the workflow's run that writes it.
    Import { import: String, run: RunId },
}

impl Followed {
    /// The run's ID on the wire: its batch's, or its import's.
    fn id(&self) -> String {
        match &self.source {
            Source::Batch { batch } => batch.to_string(),
            Source::Import { import, .. } => import.clone(),
        }
    }
}

/// The cache key of the runs of the user whose files' directory is `owner`.
fn runs_key(owner: &str) -> String {
    format!("halogen.queued-runs.{owner}")
}

/// How many seconds a change to a user's runs holds their lock at most, and waits for it.
const RUNS_LOCK_SECONDS: i64 = 5;

/// Changes the runs that the cache keeps under `key` with `change`, behind a lock, so that the runs
/// that two tabs follow at once, or that a page stops following while another starts one, are all
/// kept.
async fn change_runs(key: &str, change: impl FnOnce(&mut Vec<Followed>)) -> laravel::Result<()> {
    cache::lock(&format!("{key}:lock"), RUNS_LOCK_SECONDS.seconds())?
        .block(RUNS_LOCK_SECONDS.seconds())
        .get(|| async move {
            let mut runs: Vec<Followed> = cache::get(key).await?.unwrap_or_default();
            change(&mut runs);
            if runs.is_empty() {
                cache::forget(key).await?;
                return Ok(());
            }
            cache::put(key, runs, LIFETIME).await
        })
        .await
}

/// Follows the run `run`, whose batch is `batch`, among the runs of `user` that the panel's pages
/// show.
///
/// # Errors
///
/// Fails when the cache can't be read or written.
pub async fn follow_run<U: Authenticatable>(user: &U, run: &QueuedRun, batch: BatchId) -> laravel::Result<()> {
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
    };
    change_runs(&runs_key(&crate::export::owner(user)), |runs| runs.push(followed)).await
}

/// Follows the import `import` of `rows` rows, labelled `label`, whose workflow's run is `run`, among
/// the runs of `user` that the panel's pages show.
pub(crate) async fn follow_import<U: Authenticatable>(
    user: &U,
    import: &str,
    run: RunId,
    label: String,
    rows: u64,
) -> laravel::Result<()> {
    let followed = Followed {
        source: Source::Import {
            import: import.to_owned(),
            run,
        },
        label,
        records: rows,
    };
    change_runs(&runs_key(&crate::export::owner(user)), |runs| runs.push(followed)).await
}

/// How far a followed run has gone: none once its batch or its import's run is gone.
struct Progress {
    progress: u8,
    is_finished: bool,
    is_cancelled: bool,
}

impl Followed {
    async fn progress(&self) -> laravel::Result<Option<Progress>> {
        Ok(match &self.source {
            Source::Batch { batch } => queue::find_batch(*batch).await?.map(|batch| Progress {
                progress: batch.progress(),
                is_finished: batch.is_finished(),
                is_cancelled: batch.is_cancelled(),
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
                    })
            }
        })
    }
}

/// The runs of `user` that go on, with their progress, as the `queuedRuns` prop shows them, and
/// those that finished since the last time, at 100%, after which they are no longer followed.
pub(crate) async fn runs<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<Vec<schema::props::QueuedRun>> {
    let key = runs_key(&crate::export::owner(user));
    let followed: Vec<Followed> = cache::get(&key).await?.unwrap_or_default();
    if followed.is_empty() {
        return Ok(Vec::new());
    }
    let mut shown = Vec::with_capacity(followed.len());
    let mut over = Vec::new();
    for run in followed {
        let Some(progress) = run.progress().await? else {
            over.push(run.source);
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
        });
        if progress.is_finished || progress.is_cancelled {
            over.push(run.source);
        }
    }
    // Only the runs read here as over go, and a run followed since stays.
    if !over.is_empty() {
        change_runs(&key, |runs| runs.retain(|run| !over.contains(&run.source))).await?;
    }
    Ok(shown)
}

/// The listener of the `queuedRuns` prop of the user whose key is `user`, which each job of their
/// runs reloads.
pub(crate) fn runs_listener(user: &Value) -> LiveListener {
    LiveListener::new(
        LiveChannel::private(crate::broadcast::user_channel(user)),
        [PROGRESS_EVENT],
    )
}

/// Cancels the run of `user` whose ID is `id`: a queued run's jobs that haven't started are
/// skipped, and an import's run stops before its next chunk. A `404` for a run that isn't one of the
/// user's runs that go on.
pub(crate) async fn cancel<U: Authenticatable>(user: &U, id: &str) -> laravel::Result<()> {
    let followed: Vec<Followed> = cache::get(&runs_key(&crate::export::owner(user)))
        .await?
        .unwrap_or_default();
    let run = followed
        .into_iter()
        .find(|run| run.id() == id)
        .ok_or_else(|| laravel::abort(404))?;
    match run.source {
        Source::Batch { batch } => queue::cancel_batch(batch).await,
        Source::Import { run, .. } => laravel::workflow::cancel(run).await.map(drop),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        }
    }

    #[test]
    fn a_bulk_run_splits_its_frozen_keys_into_chunks_of_one_job_each() {
        let planned = run(250).planned(100, None, None);
        assert_eq!(planned.chunks(), 3);
        assert_eq!(planned.chunk_keys(0).len(), 100);
        assert_eq!(planned.chunk_keys(2), &planned.keys()[200..]);
        assert_eq!(planned.chunk_keys(3), &[] as &[String]);
        assert_eq!(planned.batch_name(), "halogen.action.subscribers.unsubscribe-selected");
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
}
