use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::stream::TryStreamExt;

use crate::Panel;
use crate::export::DIRECTORY;
use crate::form::{TEMPORARY_DIRECTORY, UPLOAD_LIFETIME_HOURS, disk, is_older_than};

/// The disks of a panel's files, which `halogen:prune` cleans. `None` is the default disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PanelFiles {
    /// The panel's files disk, where the uploads wait for a save.
    uploads: Option<String>,
    /// The disks of the exports' and imports' files: the panel's, and those that their `file_disk`
    /// names.
    files: Vec<Option<String>>,
    /// How many seconds the exports' and imports' files stay: a queued export's file, the rows that an
    /// import failed on, and the rows that a batch which never finished left behind.
    retention: i64,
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
        Self {
            uploads: panel.files_disk.clone(),
            files,
            retention: panel.exports_retention,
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

/// Delete the panel's stale files: the uploads that no save took within a day, and the files of
/// exports and imports older than the panel's `exports_retention`, a week unless set. Schedule it,
/// as in `schedule.command("halogen:prune").hourly()`. A file that can't be deleted is reported, the
/// others are deleted, and the command fails.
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
    if pruned.failed > 0 {
        console.error(format!(
            "Deleted {} stale files; {} couldn't be listed or deleted, as the error log reports.",
            pruned.deleted, pruned.failed,
        ));
        return Ok(1);
    }
    console.success(format!("Deleted {} stale files.", pruned.deleted));
    Ok(0)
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
