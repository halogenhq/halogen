use std::sync::Arc;

use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::stream::TryStreamExt;
use laravel::time::Span;

use crate::Panel;
use crate::activity_log::store::PruneActivity;
use crate::export::DIRECTORY;
use crate::form::{TEMPORARY_DIRECTORY, UPLOAD_LIFETIME_HOURS, disk, is_older_than};

/// What `halogen:prune` cleans: the disks of a panel's files, where `None` is the default disk, and
/// its activity log, when the panel keeps its entries for a while.
#[derive(Clone)]
pub(crate) struct PanelFiles {
    /// The panel's files disk, where the uploads wait for a save.
    uploads: Option<String>,
    /// The disks of the exports' and imports' files: the panel's, and those that their `file_disk`
    /// names.
    files: Vec<Option<String>>,
    /// How many seconds the exports' and imports' files stay: a queued export's file, the rows that an
    /// import failed on, and the rows that a batch which never finished left behind.
    retention: i64,
    /// The activity log whose older entries go, with its panel's path and how long they stay.
    activity_log: Option<(String, Span, Arc<dyn PruneActivity>)>,
}

impl PanelFiles {
    pub(crate) fn of<U>(panel: &Panel<U>) -> Self {
        let mut files = vec![panel.files_disk.clone()];
        for resource in &panel.resources {
            let named = [
                resource.export_file_disk(),
                resource.importer().and_then(|importer| importer.file_disk()),
            ];
            for disk in named.into_iter().flatten().map(|disk| Some(disk.to_owned())) {
                if !files.contains(&disk) {
                    files.push(disk);
                }
            }
        }
        let activity_log = panel.activity_log.as_ref().and_then(|log| {
            let store: Arc<dyn PruneActivity> = log.store.clone();
            Some((panel.path.to_string(), log.retention?, store))
        });
        Self {
            uploads: panel.files_disk.clone(),
            files,
            retention: panel.exports_retention,
            activity_log,
        }
    }
}

/// What a prune deleted, and how many files it couldn't list or delete.
#[derive(Debug, Default)]
struct Pruned {
    deleted: usize,
    failed: usize,
}

impl Pruned {
    fn fail(&mut self, error: laravel::Error) {
        laravel::report(error);
        self.failed += 1;
    }
}

/// Delete the panel's stale files and old activity: the uploads that no save took within a day, the
/// files of exports and imports older than the panel's `exports_retention`, a week unless set, and
/// the activity log's entries older than its `activity_log_retention`, which it keeps forever unless
/// set. Schedule it, as in `schedule.command("halogen:prune").hourly()`. A file that can't be deleted,
/// or entries that can't be, are reported, the rest is deleted, and the command fails.
#[command("halogen:prune")]
pub async fn prune(files: Inject<PanelFiles>, console: &mut Console) -> laravel::Result<u8> {
    let mut pruned = Pruned::default();
    let upload_lifetime = UPLOAD_LIFETIME_HOURS * 3600;
    prune_directory(
        files.uploads.as_deref(),
        TEMPORARY_DIRECTORY,
        upload_lifetime,
        &mut pruned,
    )
    .await;
    for disk in &files.files {
        prune_directory(disk.as_deref(), DIRECTORY, files.retention, &mut pruned).await;
    }
    let mut failed = pruned.failed > 0;
    if pruned.failed > 0 {
        console.error(format!(
            "Deleted {} stale files; {} couldn't be listed or deleted, as the error log reports.",
            pruned.deleted, pruned.failed,
        ));
    } else {
        console.success(format!("Deleted {} stale files.", pruned.deleted));
    }
    if let Some((panel, retention, store)) = &files.activity_log {
        match prune_activity(&**store, panel, *retention).await {
            Ok(deleted) => console.success(format!(
                "Deleted {deleted} activity log entries older than {retention:#}."
            )),
            Err(error) => {
                laravel::report(error);
                console.error("The activity log's old entries couldn't be deleted, as the error log reports.");
                failed = true;
            }
        }
    }
    Ok(u8::from(failed))
}

/// Deletes the entries of the activity log of `panel` written more than `retention` ago, counted back
/// on the calendar from now, and returns how many it deleted.
async fn prune_activity(store: &dyn PruneActivity, panel: &str, retention: Span) -> laravel::Result<u64> {
    let before = laravel::now()
        .checked_sub(retention)
        .map_err(|error| laravel::Error::msg(format!("the activity log's retention `{retention}`: {error}")))?;
    store.prune(panel, &before.timestamp().to_string()).await
}

/// Deletes the files in `directory` of the disk `name`, at any depth, last written more than
/// `seconds` ago.
async fn prune_directory(name: Option<&str>, directory: &str, seconds: i64, pruned: &mut Pruned) {
    let listed = match disk(name) {
        Ok(disk) => disk
            .all_files(directory)
            .try_collect::<Vec<String>>()
            .await
            .map(|paths| (disk, paths)),
        Err(error) => Err(error),
    };
    let (disk, paths) = match listed {
        Ok(listed) => listed,
        Err(error) => return pruned.fail(error),
    };
    for path in paths {
        match is_older_than(&disk, &path, seconds).await {
            Ok(false) => {}
            Ok(true) => match disk.delete(&path).await {
                Ok(()) => pruned.deleted += 1,
                Err(error) => pruned.fail(error),
            },
            Err(error) => pruned.fail(error),
        }
    }
}
