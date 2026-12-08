use std::sync::Arc;

use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::stream::TryStreamExt;
use laravel::time::Span;

use crate::activity_log::store::PruneActivity;
use crate::discussions::PruneDiscussions;
use crate::export::DIRECTORY;
use crate::form::{TEMPORARY_DIRECTORY, UPLOAD_LIFETIME_HOURS, disk, is_older_than};
use crate::resource::BoxFuture;
use crate::{Panel, Resource};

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
    /// The resources with an import, whose record of the rows that old imports wrote goes.
    imports: Vec<Arc<dyn PruneImportedRows>>,
    /// The discussions, whose messages of the records that no longer exist go.
    discussions: Option<PruneDiscussions>,
}

/// A resource's [`Resource::prune_imported_rows`], for any panel's user.
trait PruneImportedRows: Send + Sync {
    fn prune<'a>(&'a self, before: &'a str) -> BoxFuture<'a, ()>;
}

impl<U: 'static> PruneImportedRows for Arc<dyn Resource<U>> {
    fn prune<'a>(&'a self, before: &'a str) -> BoxFuture<'a, ()> {
        self.prune_imported_rows(before)
    }
}

impl PanelFiles {
    pub(crate) fn of<U: 'static>(panel: &Panel<U>) -> Self {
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
        let imports = panel
            .resources
            .iter()
            .filter(|resource| resource.importer().is_some())
            .map(|resource| Arc::new(Arc::clone(resource)) as Arc<dyn PruneImportedRows>)
            .collect();
        Self {
            uploads: panel.files_disk.clone(),
            files,
            retention: panel.exports_retention,
            activity_log,
            imports,
            discussions: PruneDiscussions::of(panel),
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
/// files of exports and imports older than the panel's `exports_retention`, a week unless set, with
/// the record of the rows that those imports wrote, and the activity log's entries older than its
/// `activity_log_retention`, which it keeps forever unless set, and the discussions' messages of
/// the records that no longer exist. Schedule it, as in `schedule.command("halogen:prune").hourly()`. A file that can't be deleted,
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
    let before = imports_before(laravel::now().timestamp().as_millisecond(), files.retention);
    for resource in &files.imports {
        if let Err(error) = resource.prune(&before).await {
            laravel::report(error);
            console.error("The record of old imports' rows couldn't be deleted, as the error log reports.");
            failed = true;
        }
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
    if let Some(discussions) = &files.discussions {
        match discussions.prune().await {
            Ok(deleted) => console.success(format!(
                "Deleted {deleted} discussion messages of records that no longer exist."
            )),
            Err(error) => {
                laravel::report(error);
                console.error("The discussions of deleted records couldn't be deleted, as the error log reports.");
                failed = true;
            }
        }
    }
    Ok(u8::from(failed))
}

/// The smallest id of an import that started `seconds` before the moment `now`, in milliseconds
/// since the epoch, or later: an import's id is a ULID, whose text sorts by the time that it starts
/// with.
fn imports_before(now: i64, seconds: i64) -> String {
    let millis = now.saturating_sub(seconds.saturating_mul(1000));
    laravel::str::Ulid::from_parts(u64::try_from(millis).unwrap_or_default(), 0).to_string()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_imports_before_a_moment_are_those_whose_ids_sort_below_it() {
        let started = laravel::str::Ulid::from_parts(1_800_000_000_000, u128::MAX).to_string();
        assert!(
            imports_before(1_800_000_000_000, 3600) < started,
            "an import is kept for an hour"
        );
        assert!(
            imports_before(1_800_003_600_001, 3600) > started,
            "and goes an hour later"
        );
        assert_eq!(
            imports_before(0, 3600),
            "00000000000000000000000000",
            "before the epoch"
        );
    }
}
