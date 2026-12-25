use laravel::cache;
use laravel::event::Event;
use laravel::time::{Timestamp, ToSpan};
use spatie_backup::backup::RunOptions;
use spatie_backup::commands::{BackupCommand, BackupManager, CommonOptions};
use spatie_backup::events::{
    BackupHasFailed, BackupWasSuccessful, CleanupWasSuccessful, HealthyBackupWasFound, UnhealthyBackupWasFound,
};
use tokio::sync::Mutex;
use tokio_util::task::AbortOnDropHandle;

use crate::destinations::{destination_id, forget, found, now};

// What `backup:run --isolated` answers while another backup command holds the lock.
const BUSY: u8 = 75;

/// Makes a backup as `backup:run --isolated` does, and answers whether it made one: none while another backup command
/// holds laravel-backup's lock, such as the night's.
pub(crate) async fn make() -> laravel::Result<bool> {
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
    // The archive is made on a task of its own, as the crate's commands do, which the run's timeout stops too.
    let (code, _) = AbortOnDropHandle::new(laravel::task::spawn(work)).await??;
    forget().await?;
    Ok(code != BUSY)
}

/// When the last run failed on one destination, scheduled ones too, until a run succeeds.
pub(crate) async fn failed_at(destination: &str) -> laravel::Result<Option<Timestamp>> {
    cache::get(&key(destination)).await
}

// A failure that names no disk is the whole run's.
fn key(destination: &str) -> String {
    format!("halogen-backup.failed_at.{destination}")
}

pub(crate) const WHOLE_RUN: &str = "*";

async fn succeeded(event: &BackupWasSuccessful) -> laravel::Result<()> {
    cache::forget(&key(&destination_id(&event.backup_name, &event.disk_name))).await?;
    cache::forget(&key(WHOLE_RUN)).await?;
    forget().await
}

async fn failed(event: &BackupHasFailed) -> laravel::Result<()> {
    let destination = match (&event.backup_name, &event.disk_name) {
        (Some(backup), Some(disk)) => destination_id(backup, disk),
        _ => WHOLE_RUN.to_owned(),
    };
    tracing::error!(
        backup = ?event.backup_name,
        disk = ?event.disk_name,
        error = %event.error,
        "halogen-backup: a backup failed"
    );
    cache::put(&key(&destination), laravel::now().timestamp(), 30.days()).await?;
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
