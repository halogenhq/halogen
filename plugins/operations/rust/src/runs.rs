use std::any::TypeId;
use std::collections::{HashMap, HashSet};
use std::sync::{PoisonError, RwLock};
use std::time::Duration;

use halogen::events::{QueuedActionEnd, QueuedActionEnded, QueuedActionStarted};
use halogen::{HasColor, HasOptions};
use laravel::auth::Authenticatable;
use laravel::db::{self, Values, col, values};
use laravel::event::Event;
use laravel::lang;
use laravel::model::model;
use laravel::queue::events::{JobOutcome, JobProcessed};
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::tasks::SLUG;
use crate::{OperationsUser, Tasks};

const TABLE: &str = "halogen_operations_runs";

/// How long the finished jobs stay when no panel sets their retention.
pub(crate) const WEEK: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// What a row of the finished jobs ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, halogen::HasLabel)]
#[serde(rename_all = "snake_case")]
pub enum RunKind {
    #[label("Job")]
    Job,
    /// An action of a panel that runs on the queue.
    #[label("Panel action")]
    Action,
    #[label("Task")]
    Task,
}

/// How a job, an action or a task ended.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, halogen::HasLabel, HasColor,
)]
#[serde(rename_all = "snake_case")]
pub enum RunOutcome {
    /// A task or an action that hasn't ended.
    #[label("Running")]
    #[color(Info)]
    Running,
    #[label("Succeeded")]
    #[color(Success)]
    Succeeded,
    /// A task that put its work on a queue, as `Tasks::add_queuing` names it.
    #[label("Queued")]
    #[color(Info)]
    Queued,
    #[label("Failed")]
    #[color(Danger)]
    Failed,
    #[label("Cancelled")]
    #[color(Gray)]
    Cancelled,
    /// A job that was deleted or debounced, or whose model is gone.
    #[label("Skipped")]
    #[color(Gray)]
    Skipped,
}

/// A job or a queued action that ended, or a task that may still run. It holds no payload, input, output or error.
#[model(table = "halogen_operations_runs")]
pub struct FinishedJob {
    pub id: i64,
    pub run_id: String,
    pub kind: RunKind,
    /// The job's registered name, or the action's.
    pub name: String,
    pub label: String,
    pub connection: Option<String>,
    pub queue: Option<String>,
    pub attempts: Option<i32>,
    pub outcome: RunOutcome,
    pub duration_ms: Option<i64>,
    pub started_at: Option<Timestamp>,
    pub finished_at: Option<Timestamp>,
    pub panel: Option<String>,
    pub tenant: Option<String>,
    /// The key of the user who started an action or a task.
    pub user_id: Option<String>,
}

/// What the application's panels ask the plugin to keep, which each adds as it boots.
#[derive(Default)]
pub(crate) struct Recorder(RwLock<Kept>);

#[derive(Default)]
struct Kept {
    jobs: bool,
    without: HashSet<String>,
    retention: Option<Duration>,
    queuing: HashSet<&'static str>,
    /// The type of the users of each panel, by its path.
    users: HashMap<String, TypeId>,
}

impl Recorder {
    pub(crate) fn serves<U: 'static>(&self, panel: &str) {
        let mut kept = self.0.write().unwrap_or_else(PoisonError::into_inner);
        kept.users.insert(panel.to_owned(), TypeId::of::<U>());
    }

    pub(crate) fn keep_jobs(&self, retention: Duration, without: &[String]) {
        let mut kept = self.0.write().unwrap_or_else(PoisonError::into_inner);
        kept.jobs = true;
        kept.without.extend(without.iter().cloned());
        // Two panels share the table, so the shorter period holds.
        kept.retention = Some(kept.retention.map_or(retention, |other| other.min(retention)));
    }

    pub(crate) fn keep_tasks<U: OperationsUser>(&self, tasks: &Tasks<U>) {
        let mut kept = self.0.write().unwrap_or_else(PoisonError::into_inner);
        kept.queuing.extend(tasks.queuing());
    }

    fn keeps_job(&self, name: &str) -> bool {
        let kept = self.0.read().unwrap_or_else(PoisonError::into_inner);
        // The jobs of a queued action, which has one row, by its events.
        kept.jobs && !name.starts_with("halogen.actions.") && !kept.without.contains(name)
    }

    fn keeps(&self, kind: RunKind) -> bool {
        kind == RunKind::Task || self.0.read().unwrap_or_else(PoisonError::into_inner).jobs
    }

    fn queues(&self, task: &str) -> bool {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .queuing
            .contains(task)
    }

    fn has_users<U: 'static>(&self, panel: &str) -> bool {
        self.0.read().unwrap_or_else(PoisonError::into_inner).users.get(panel) == Some(&TypeId::of::<U>())
    }

    fn retention(&self) -> Duration {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .retention
            .unwrap_or(WEEK)
    }
}

// An error is reported and dropped: a job that ran doesn't fail for the row that it lacks.
fn kept(result: laravel::Result<()>) {
    if let Err(error) = result {
        laravel::report(error);
    }
}

pub(crate) async fn on_job(event: Event<JobProcessed>) {
    kept(job_ended(&event).await);
}

pub(crate) async fn on_started(event: Event<QueuedActionStarted>) {
    kept(action_started(&event).await);
}

pub(crate) async fn on_ended(event: Event<QueuedActionEnded>) {
    kept(action_ended(&event).await);
}

async fn job_ended(event: &JobProcessed) -> laravel::Result<()> {
    let outcome = match event.outcome {
        JobOutcome::Succeeded => RunOutcome::Succeeded,
        JobOutcome::Failed => RunOutcome::Failed,
        JobOutcome::Deleted | JobOutcome::Debounced | JobOutcome::MissingModels => RunOutcome::Skipped,
        // The job runs again, and ends then.
        _ => return Ok(()),
    };
    let job = &event.job;
    if !laravel::resolve::<Recorder>().await?.keeps_job(&job.name) {
        return Ok(());
    }
    let run_id = job.id.to_string();
    let row = values! {
        run_id: run_id.as_str(),
        kind: RunKind::Job,
        name: short(&job.name),
        label: short(&job.name),
        connection: short(&job.connection),
        queue: short(&job.queue),
        attempts: i32::try_from(job.attempt).unwrap_or(i32::MAX),
        outcome: outcome,
        duration_ms: i64::try_from(event.duration.as_millis()).unwrap_or(i64::MAX),
        finished_at: laravel::now().timestamp(),
    };
    if db::table(TABLE).insert_or_ignore(row.clone()).await? == 0 {
        // A failed job that was retried: its last end is the newest row.
        db::table(TABLE)
            .filter(col("run_id").eq(run_id.as_str()))
            .delete()
            .await?;
        db::table(TABLE).insert(row).await?;
    }
    Ok(())
}

async fn action_started(event: &QueuedActionStarted) -> laravel::Result<()> {
    let kind = kind_of(event.resource.as_deref());
    if !laravel::resolve::<Recorder>().await?.keeps(kind) {
        return Ok(());
    }
    db::table(TABLE)
        .insert_or_ignore(
            run_row(
                &event.run,
                kind,
                &event.action,
                &event.label,
                &event.panel,
                event.tenant.as_deref(),
                &event.actor,
            )
            .set("outcome", RunOutcome::Running)
            .set("started_at", laravel::now().timestamp()),
        )
        .await?;
    Ok(())
}

async fn action_ended(event: &QueuedActionEnded) -> laravel::Result<()> {
    let kind = kind_of(event.resource.as_deref());
    let recorder = laravel::resolve::<Recorder>().await?;
    if !recorder.keeps(kind) {
        return Ok(());
    }
    let outcome = match event.end {
        QueuedActionEnd::Finished if kind == RunKind::Task && recorder.queues(&event.action) => RunOutcome::Queued,
        QueuedActionEnd::Finished => RunOutcome::Succeeded,
        QueuedActionEnd::Cancelled => RunOutcome::Cancelled,
        // It failed, or ended in a way that Halogen adds.
        _ => RunOutcome::Failed,
    };
    let now = laravel::now().timestamp();
    let started = FinishedJob::query()
        .filter(FinishedJob::run_id.eq(event.run.as_str()))
        .first()
        .await?;
    let Some(started) = started else {
        // A run that was cancelled before a worker took it never started.
        db::table(TABLE)
            .insert_or_ignore(
                run_row(
                    &event.run,
                    kind,
                    &event.action,
                    &event.label,
                    &event.panel,
                    event.tenant.as_deref(),
                    &event.actor,
                )
                .set("outcome", outcome)
                .set("finished_at", now),
            )
            .await?;
        return Ok(());
    };
    let took = started
        .started_at
        .and_then(|at| i64::try_from(now.duration_since(at).as_millis()).ok());
    db::table(TABLE)
        .filter(col("id").eq(started.id))
        .update(values! { outcome: outcome, duration_ms: took, finished_at: now })
        .await?;
    Ok(())
}

// The plugin's tasks are the actions of one resource, which a cluster files under its own path.
fn kind_of(resource: Option<&str>) -> RunKind {
    match resource.and_then(|slug| slug.rsplit('/').next()) {
        Some(SLUG) => RunKind::Task,
        _ => RunKind::Action,
    }
}

fn run_row(
    run: &str,
    kind: RunKind,
    action: &str,
    label: &str,
    panel: &str,
    tenant: Option<&str>,
    actor: &Value,
) -> Values {
    values! {
        run_id: run.to_owned(),
        kind: kind,
        name: short(action),
        label: short(label),
        panel: short(panel),
        tenant: tenant.map(short),
        user_id: key_text(actor),
    }
}

fn key_text(actor: &Value) -> Option<String> {
    match actor {
        Value::Null => None,
        Value::String(key) => Some(key.clone()),
        key => Some(key.to_string()),
    }
}

// What a string column holds on every database.
fn short(text: &str) -> String {
    text.chars().take(255).collect()
}

/// Ends the runs whose worker died, and deletes the rows past their time: a task's runs after a year.
pub(crate) async fn prune() -> laravel::Result<u64> {
    let now = laravel::now();
    db::table(TABLE)
        .filter(col("finished_at").is_null())
        .filter(col("started_at").lt((now.clone() - 1.day()).timestamp()))
        .update(values! { outcome: RunOutcome::Failed, finished_at: now.timestamp() })
        .await?;
    let retention = laravel::resolve::<Recorder>().await?.retention();
    let jobs = FinishedJob::query()
        .filter(FinishedJob::kind.ne(RunKind::Task))
        .filter(FinishedJob::finished_at.lt((now.clone() - retention).timestamp()))
        .delete()
        .await?;
    let tasks = FinishedJob::query()
        .filter(FinishedJob::kind.eq(RunKind::Task))
        .filter(FinishedJob::finished_at.lt((now - 1.year()).timestamp()))
        .delete()
        .await?;
    Ok(jobs + tasks)
}

/// How long a run took, such as `340 ms`, `12.3 s` or `3 min 12 s`.
pub(crate) fn took(milliseconds: i64) -> String {
    unbroken(&match milliseconds {
        ..1_000 => lang::get!(":count ms", count = milliseconds),
        1_000..60_000 => {
            let tenths = milliseconds / 100;
            lang::get!(":count s", count = format!("{}.{}", tenths / 10, tenths % 10))
        }
        _ => lang::get!(
            ":minutes min :seconds s",
            minutes = milliseconds / 60_000,
            seconds = milliseconds / 1_000 % 60
        ),
    })
}

// A line breaks before a number alone, so that none parts a number from its unit.
fn unbroken(length: &str) -> String {
    let mut joined = String::with_capacity(length.len());
    for part in length.split(' ') {
        if !joined.is_empty() {
            joined.push(if part.starts_with(|first: char| first.is_ascii_digit()) {
                ' '
            } else {
                '\u{a0}'
            });
        }
        joined.push_str(part);
    }
    joined
}

/// The names of the users whose keys are `keys`, by key. One whom the application doesn't find goes by the key.
pub(crate) async fn names<U: OperationsUser>(mut keys: Vec<String>) -> laravel::Result<HashMap<String, String>> {
    keys.sort_unstable();
    keys.dedup();
    let mut names = HashMap::new();
    for key in keys {
        let user = match parsed::<U>(&key) {
            Some(id) => U::find_for_operations(id).await?,
            None => None,
        };
        let name = match user {
            Some(user) => halogen::user_name(&user).await?,
            None => key.clone(),
        };
        names.insert(key, name);
    }
    Ok(names)
}

/// The path of the panel that a run started in, and the key of who started it.
pub(crate) type Starter = (Option<String>, Option<String>);

/// The names of who started the runs. One whose panel has users of another type goes by the key, which is someone
/// else's here.
pub(crate) async fn starters<U: OperationsUser>(starters: Vec<Starter>) -> laravel::Result<HashMap<Starter, String>> {
    let recorder = laravel::resolve::<Recorder>().await?;
    let (ours, others): (Vec<Starter>, Vec<Starter>) = starters
        .into_iter()
        .partition(|(panel, _)| panel.as_deref().is_some_and(|panel| recorder.has_users::<U>(panel)));
    let names = names::<U>(ours.iter().filter_map(|(_, user)| user.clone()).collect()).await?;
    let ours = ours.into_iter().filter_map(|starter| {
        let name = names.get(starter.1.as_ref()?)?.clone();
        Some((starter, name))
    });
    let others = others.into_iter().filter_map(|starter| {
        let key = starter.1.clone()?;
        Some((starter, key))
    });
    Ok(ours.chain(others).collect())
}

/// The users who started the open panel's actions and tasks, each a key and a name, by name.
pub(crate) async fn people<U: OperationsUser>() -> laravel::Result<Vec<(String, String)>> {
    let panel = halogen::panel::<U>().await?.path().to_owned();
    let keys: Vec<Option<String>> = FinishedJob::query()
        .filter(FinishedJob::kind.is_in([RunKind::Action, RunKind::Task]))
        .filter(FinishedJob::panel.eq(Some(panel)))
        .filter(FinishedJob::user_id.is_not_null())
        .select_column(FinishedJob::user_id)
        .distinct()
        .pluck(FinishedJob::user_id)
        .await?;
    let names = names::<U>(keys.into_iter().flatten().collect()).await?;
    let mut people: Vec<_> = names.into_iter().collect();
    people.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(people)
}

fn parsed<U: Authenticatable>(key: &str) -> Option<U::Id> {
    serde_json::from_str(key)
        .or_else(|_| serde_json::from_value(Value::String(key.to_owned())))
        .ok()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Duration, Recorder, RunKind, WEEK, key_text, kind_of};

    #[test]
    fn two_panels_share_the_shorter_time_and_the_names_left_out() {
        let two_days = Duration::from_secs(2 * 24 * 60 * 60);
        let recorder = Recorder::default();
        assert!(!recorder.keeps_job("tests.send-reminder"));
        recorder.keep_jobs(WEEK, &[]);
        recorder.keep_jobs(two_days, &["tests.count-view".to_owned()]);
        recorder.keep_jobs(4 * WEEK, &[]);
        assert_eq!(recorder.retention(), two_days);
        assert!(recorder.keeps_job("tests.send-reminder"));
        assert!(!recorder.keeps_job("tests.count-view"));
    }

    #[test]
    fn the_jobs_of_a_queued_action_are_left_out() {
        let recorder = Recorder::default();
        recorder.keep_jobs(WEEK, &[]);
        assert!(!recorder.keeps_job("halogen.actions.queued:User:DatabaseNotification"));
        assert!(recorder.keeps_job("halogen.exports.plan"));
    }

    #[test]
    fn a_run_of_the_tasks_resource_is_a_tasks() {
        assert_eq!(kind_of(Some("operations-tasks")), RunKind::Task);
        assert_eq!(kind_of(Some("operations/operations-tasks")), RunKind::Task);
        assert_eq!(kind_of(Some("posts")), RunKind::Action);
        assert_eq!(kind_of(None), RunKind::Action);
    }

    #[test]
    fn a_users_key_is_kept_as_text() {
        assert_eq!(key_text(&json!(3)).as_deref(), Some("3"));
        assert_eq!(key_text(&json!("01J")).as_deref(), Some("01J"));
        assert_eq!(key_text(&json!(null)), None);
    }
}
