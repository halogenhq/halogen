use laravel::cache;
use laravel::event::Event;
use laravel::queue::{Queueable, job};
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use spatie_backup::backup::RunOptions;
use spatie_backup::commands::{BackupCommand, BackupManager, CommonOptions};
use spatie_backup::events::{
    BackupHasFailed, BackupWasSuccessful, CleanupWasSuccessful, HealthyBackupWasFound, UnhealthyBackupWasFound,
};
use tokio::sync::Mutex;
use tokio_util::task::AbortOnDropHandle;

use crate::destinations::{destination_id, forget, found, now};

const RUN: &str = "halogen-backup.run";
// What `backup:run --isolated` answers while another backup command holds the lock.
const BUSY: u8 = 75;

/// How far the last "Back up now" has come.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunState {
    /// The job waits for a worker.
    Queued,
    Running,
    Finished,
    /// Another backup command was running, so this one made none.
    Skipped,
    Failed(String),
}

/// The last "Back up now", as the application's cache keeps it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run {
    /// Who started it.
    pub by: String,
    pub state: RunState,
    /// When it came to this state.
    pub at: Timestamp,
}

impl Run {
    /// Whether the run still waits or works.
    pub fn is_on(&self) -> bool {
        matches!(self.state, RunState::Queued | RunState::Running)
    }

    pub(crate) async fn last() -> laravel::Result<Option<Self>> {
        cache::get(RUN).await
    }

    pub(crate) async fn keep(by: &str, state: RunState) -> laravel::Result<()> {
        let run = Self {
            by: by.to_owned(),
            at: laravel::now().timestamp(),
            state,
        };
        // A worker that dies leaves its run on, for as long as the job's unique lock refuses another.
        let lifetime = if run.is_on() { 1.day() } else { 30.days() };
        cache::put(RUN, run, lifetime).await?;
        Ok(())
    }
}

/// Makes a backup as `backup:run --isolated` does, for the user named `by`.
#[derive(Debug, Clone, Queueable)]
pub struct MakeBackup {
    pub by: String,
}

#[job(name = "halogen-backup.make-backup", timeout = 6.hours(), unique_for = 1.day())]
impl MakeBackup {
    async fn handle(self) -> laravel::Result<()> {
        Run::keep(&self.by, RunState::Running).await?;
        let manager = laravel::resolve::<Mutex<BackupManager>>().await?;
        let command = BackupCommand::Run {
            options: RunOptions::default(),
            common: CommonOptions {
                isolated: Some(BUSY),
                ..CommonOptions::default()
            },
        };
        let now = now().await?;
        let work = async move { manager.lock().await.execute(&command, now.into()).await };
        // The archive is made on a task of its own, as the crate's commands do, which a timeout stops too.
        let (code, _) = AbortOnDropHandle::new(laravel::task::spawn(work)).await??;
        let state = if code == BUSY {
            RunState::Skipped
        } else {
            RunState::Finished
        };
        Run::keep(&self.by, state).await?;
        forget().await
    }

    async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        Run::keep(&self.by, RunState::Failed(error.to_string())).await?;
        forget().await
    }
}

/// What the last runs did on one destination, scheduled ones too.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Outcome {
    pub succeeded_at: Option<Timestamp>,
    /// The last failure, until a run succeeds.
    pub failure: Option<(Timestamp, String)>,
}

impl Outcome {
    pub(crate) async fn of(destination: &str) -> laravel::Result<Self> {
        Ok(cache::get(&key(destination)).await?.unwrap_or_default())
    }
}

// A failure that names no disk is the whole run's.
fn key(destination: &str) -> String {
    format!("halogen-backup.outcome.{destination}")
}

pub(crate) const WHOLE_RUN: &str = "*";

async fn succeeded(event: &BackupWasSuccessful) -> laravel::Result<()> {
    let outcome = Outcome {
        succeeded_at: Some(laravel::now().timestamp()),
        failure: None,
    };
    cache::put(
        &key(&destination_id(&event.backup_name, &event.disk_name)),
        outcome,
        30.days(),
    )
    .await?;
    cache::forget(&key(WHOLE_RUN)).await?;
    forget().await
}

async fn failed(event: &BackupHasFailed) -> laravel::Result<()> {
    let destination = match (&event.backup_name, &event.disk_name) {
        (Some(backup), Some(disk)) => destination_id(backup, disk),
        _ => WHOLE_RUN.to_owned(),
    };
    let outcome = Outcome {
        failure: Some((laravel::now().timestamp(), event.error.clone())),
        ..Outcome::of(&destination).await?
    };
    cache::put(&key(&destination), outcome, 30.days()).await?;
    Ok(())
}

// An error from a listener fails the backup that it listens to.
fn kept(result: laravel::Result<()>) {
    if let Err(error) = result {
        tracing::warn!(%error, "halogen-backup: the panel doesn't show a backup event");
    }
}

pub(crate) async fn on_success(event: Event<BackupWasSuccessful>) {
    kept(succeeded(&event).await);
}

pub(crate) async fn on_failure(event: Event<BackupHasFailed>) {
    kept(failed(&event).await);
}

pub(crate) async fn on_cleanup(_event: Event<CleanupWasSuccessful>) {
    kept(forget().await);
}

pub(crate) async fn on_healthy(event: Event<HealthyBackupWasFound>) {
    kept(found(&event.backup_name, &event.disk_name, true).await);
}

pub(crate) async fn on_unhealthy(event: Event<UnhealthyBackupWasFound>) {
    kept(found(&event.backup_name, &event.disk_name, false).await);
}
