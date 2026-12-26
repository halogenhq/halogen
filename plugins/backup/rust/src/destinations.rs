use std::time::SystemTime;

use laravel::cache;
use laravel::time::ToSpan;
use spatie_backup::commands::BackupManager;
use spatie_backup::monitor::{self, BackupDestinationStatus};
use tokio::sync::Mutex;

const READING: &str = "halogen-backup.reading";
const UNHEALTHY: &str = "halogen-backup.unhealthy";

pub(crate) async fn now() -> laravel::Result<SystemTime> {
    Ok(SystemTime::try_from(laravel::now().timestamp())?)
}

/// The monitored destinations with their archives. A reading asks a disk for each archive's size in a
/// request of its own, so it's kept for a minute.
pub(crate) async fn destinations() -> laravel::Result<Vec<BackupDestinationStatus>> {
    cache::remember(READING, 1.minute(), read).await
}

/// The same from the disks, before something that can't be taken back. The log has what each failed check says, which
/// the destination's card leaves out.
pub(crate) async fn read() -> laravel::Result<Vec<BackupDestinationStatus>> {
    let manager = laravel::resolve::<Mutex<BackupManager>>().await?;
    let manager = manager.lock().await;
    let statuses = monitor::statuses(&manager.config, &manager.storage, &manager.checks, now().await?.into()).await?;
    for status in &statuses {
        for failure in &status.failure_messages {
            tracing::warn!(
                backup = status.backup_name,
                disk = status.disk_name,
                check = failure.check,
                message = failure.message,
                "halogen-backup: a monitored destination fails a check"
            );
        }
    }
    let unhealthy: Vec<_> = statuses.iter().filter(|status| !status.is_healthy()).map(id).collect();
    cache::put(UNHEALTHY, unhealthy, 30.days()).await?;
    Ok(statuses)
}

/// Forgets the reading, once the disks have changed.
pub(crate) async fn forget() -> laravel::Result<()> {
    cache::forget(READING).await?;
    Ok(())
}

/// How many destinations the last reading, or the last `backup:monitor`, found unhealthy.
pub(crate) async fn unhealthy() -> laravel::Result<usize> {
    let unhealthy: Option<Vec<String>> = cache::get(UNHEALTHY).await?;
    Ok(unhealthy.map_or(0, |unhealthy| unhealthy.len()))
}

/// Takes what `backup:monitor` found of one destination.
pub(crate) async fn found(backup_name: &str, disk_name: &str, healthy: bool) -> laravel::Result<()> {
    let destination = destination_id(backup_name, disk_name);
    let mut unhealthy: Vec<String> = cache::get(UNHEALTHY).await?.unwrap_or_default();
    unhealthy.retain(|unhealthy| *unhealthy != destination);
    if !healthy {
        unhealthy.push(destination);
    }
    cache::put(UNHEALTHY, unhealthy, 30.days()).await?;
    Ok(())
}

pub(crate) fn id(status: &BackupDestinationStatus) -> String {
    destination_id(&status.backup_name, &status.disk_name)
}

pub(crate) fn destination_id(backup_name: &str, disk_name: &str) -> String {
    format!("{disk_name}:{backup_name}")
}
