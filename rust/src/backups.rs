use std::cmp::Ordering;

use halogen::action::{Actions, BulkActions, DeleteAction, ResourceAction};
use halogen::form::Form;
use halogen::store::{Capability, RecordStore};
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::widgets::Widgets;
use halogen::{Action, ActionDefinition, ActionResult, Badge, Color, Icon, Notification, Status};
use laravel::auth::Access;
use laravel::http::Download;
use laravel::rate_limit::Limit;
use laravel::storage::Disk;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;
use spatie_backup::commands::BackupManager;
use spatie_backup::monitor::BackupDestinationStatus;
use tokio::sync::Mutex;

use crate::destinations::{self, destinations};
use crate::runs::{MakeBackup, Run, RunState};
use crate::widgets::{DestinationCards, LastRun};
use crate::{BackupPolicy, BackupUser, Placement};

/// An archive on a disk, as it was read.
#[derive(halogen::Row, Serialize, Clone, Debug)]
pub struct Backup {
    /// The disk and the path in hexadecimal, since a path has slashes and a route's key has none.
    #[row(key)]
    pub id: String,
    pub name: String,
    pub backup_name: String,
    pub disk: String,
    pub size: i64,
    pub made_at: Timestamp,
    /// Whether it is the last one of its destination.
    pub is_newest: bool,
}

impl Backup {
    fn path(&self) -> String {
        format!("{}/{}", self.backup_name, self.name)
    }
}

fn backups(statuses: Vec<BackupDestinationStatus>) -> laravel::Result<Vec<Backup>> {
    let mut backups = Vec::new();
    for status in statuses {
        for (index, backup) in status.backups.iter().enumerate() {
            backups.push(Backup {
                id: key(&status.disk_name, &backup.path),
                name: backup.path.rsplit('/').next().unwrap_or(&backup.path).to_owned(),
                backup_name: status.backup_name.clone(),
                disk: status.disk_name.clone(),
                size: i64::try_from(backup.size_in_bytes)?,
                made_at: Timestamp::from_millisecond(backup.date.timestamp_millis())?,
                is_newest: index == 0,
            });
        }
    }
    Ok(backups)
}

fn key(disk: &str, path: &str) -> String {
    format!("{disk}:{path}")
        .bytes()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The archives of every monitored destination.
pub struct Backups;

impl<U: BackupUser> TableSource<U> for Backups {
    type Row = Backup;

    const SORTABLE: &'static [&'static str] = &["id", "name", "disk", "size", "made_at"];
    const SEARCHABLE: bool = true;

    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<Backup>> {
        let search = query.search.as_deref().unwrap_or_default().to_lowercase();
        let mut found = backups(destinations().await?)?;
        found.retain(|backup| {
            [&backup.name, &backup.backup_name, &backup.disk]
                .iter()
                .any(|text| text.to_lowercase().contains(&search))
        });
        found.sort_by(|a, b| {
            query.sort.iter().fold(Ordering::Equal, |order, (column, direction)| {
                order.then_with(|| {
                    let order = match *column {
                        "name" => a.name.cmp(&b.name),
                        "disk" => a.disk.cmp(&b.disk),
                        "size" => a.size.cmp(&b.size),
                        "made_at" => a.made_at.cmp(&b.made_at),
                        _ => a.id.cmp(&b.id),
                    };
                    match direction {
                        SortDirection::Asc => order,
                        SortDirection::Desc => order.reverse(),
                    }
                })
            })
        });
        let total = found.len() as u64;
        let rows = found
            .into_iter()
            .skip(usize::try_from(query.offset())?)
            .take(usize::try_from(query.per_page)?)
            .collect();
        Ok(SourcePage {
            rows,
            total: Some(total),
        })
    }
}

impl<U: BackupUser> RecordStore<U> for Backups {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete, Capability::Exists];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<Backup>> {
        let backups = backups(destinations().await?)?;
        Ok(backups.into_iter().find(|backup| backup.id == key))
    }

    // Whoever may list the backups finds every one, so one that `find` doesn't give is gone.
    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        Ok(backups(destinations().await?)?.iter().any(|backup| backup.id == key))
    }

    // The disks say which archive is the newest now, whatever the list showed.
    async fn delete(&self, key: &str, _user: &U) -> laravel::Result<()> {
        let backups = backups(destinations::read().await?)?;
        let Some(backup) = backups.into_iter().find(|backup| backup.id == key) else {
            return Err(laravel::abort(404));
        };
        if backup.is_newest {
            return Err(laravel::abort_with(409, "It is the last backup of its destination."));
        }
        disk(&backup.disk).await?.delete(&backup.path()).await?;
        destinations::forget().await
    }
}

async fn disk(name: &str) -> laravel::Result<Disk> {
    let manager = laravel::resolve::<Mutex<BackupManager>>().await?;
    Ok(manager.lock().await.storage.disk(name)?)
}

#[halogen::resource(
    store = Backups,
    policy = BackupPolicy,
    configuration = Placement,
    record_title_attribute = Backup::name,
    navigation_icon = Icon::DatabaseBackup,
    without_create_page,
    without_edit_page,
    without_view_page
)]
impl<U: BackupUser> halogen::StoreHooks for BackupResource<U> {
    fn form(form: Form<Backup>) -> Form<Backup> {
        form
    }

    fn table(table: Table<Backup>) -> Table<Backup> {
        table
            .columns((
                TextColumn::new(Backup::name).label("Archive").searchable().sortable(),
                TextColumn::new(Backup::disk).badge().searchable().sortable(),
                TextColumn::new(Backup::size)
                    .divide_by(1024 * 1024)
                    .numeric(2)
                    .suffix(" MB")
                    .sortable(),
                TextColumn::new(Backup::made_at)
                    .label("Made")
                    .since()
                    .date_time_tooltip()
                    .sortable(),
            ))
            .default_sort(Backup::made_at, SortDirection::Desc)
            .poll(10.seconds())
            .empty_state_heading("No backups")
            .empty_state_description("Back up now, or schedule backup:run.")
            .empty_state_icon(Icon::DatabaseBackup)
            .paginated([25, 50, 100])
    }

    fn header_widgets(widgets: Widgets<U>) -> Widgets<U> {
        widgets
            .add_with::<LastRun<U>>(|widget| widget.poll(10.seconds()))
            .add_with::<DestinationCards<U>>(|widget| widget.poll(10.seconds()))
    }

    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_resource_action::<BackUpNow>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DownloadBackup>().add::<DeleteAction>()
    }

    // Each deletion reads the disks, and a selection could take all but one archive at a press.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
    }

    async fn navigation_badge(_user: &U) -> laravel::Result<Option<Badge>> {
        let count = destinations::unhealthy().await?;
        Ok((count > 0).then(|| Badge::new(count).color(Color::Danger)))
    }
}

/// Queues a whole backup, as `backup:run --isolated` makes it.
#[derive(Action)]
pub struct BackUpNow;

impl<U: BackupUser> ResourceAction<BackupResource<U>> for BackUpNow {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Back up now")
            .icon(Icon::DatabaseBackup)
            .rate_limit(Limit::per_hour(5))
            .requires_confirmation()
            .modal_description("It backs up the databases and the files on the queue, and this page follows it.")
    }

    async fn authorize(user: &U) -> laravel::Result<Access> {
        Ok(BackupPolicy::manage(user))
    }

    async fn handle(user: &U, _input: ()) -> laravel::Result<ActionResult> {
        if Run::last().await?.is_some_and(|run| run.is_on()) {
            let notification = Notification::new("A backup is on its way already.").status(Status::Warning);
            return Ok(ActionResult::notify(notification));
        }
        let by = name(user)?;
        Run::keep(&by, RunState::Queued).await?;
        let job = MakeBackup { by: by.clone() }.dispatch();
        let queued = match laravel::resolve::<crate::Queue>().await?.0.clone() {
            Some(queue) => job.on_queue(queue).await,
            None => job.await,
        };
        if let Err(error) = queued {
            Run::keep(&by, RunState::Failed(error.to_string())).await?;
            return Err(error);
        }
        Ok(ActionResult::success("The backup is on its way."))
    }
}

fn name<U: BackupUser>(user: &U) -> laravel::Result<String> {
    let name = serde_json::to_value(user)?
        .get("name")
        .and_then(|name| name.as_str())
        .map(str::to_owned);
    Ok(name.unwrap_or_else(|| "a user of the panel".to_owned()))
}

/// Streams an archive from its disk, once the user has confirmed their password.
#[derive(Action)]
pub struct DownloadBackup;

impl<U: BackupUser> Action<BackupResource<U>> for DownloadBackup {
    type Input = ();

    fn definition(definition: ActionDefinition<Backup, ()>) -> ActionDefinition<Backup, ()> {
        definition
            .label("Download")
            .icon(Icon::Download)
            .downloads()
            .requires_password_confirmation()
    }

    async fn authorize(user: &U, _backup: &Backup) -> laravel::Result<Access> {
        Ok(BackupPolicy::download(user))
    }

    async fn handle(backup: &mut Backup, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        let disk = disk(&backup.disk).await?;
        Ok(ActionResult::download(
            stream(&disk, &backup.path(), &backup.name).await?,
        ))
    }
}

async fn stream(disk: &Disk, path: &str, name: &str) -> laravel::Result<Download> {
    let file = disk.read_stream(path).await?;
    Ok(Download::try_stream(name, file.stream))
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::time::Duration;

    use laravel::Application;
    use laravel::config::filesystems::LocalDisk;
    use laravel::http::IntoResponse;
    use laravel::stream::StreamExt;

    use super::*;

    // A sparse file takes no room, and nothing that buffers a tebibyte answers in time.
    #[tokio::test]
    async fn a_download_sends_its_first_bytes_without_reading_the_archive() {
        let root = std::env::temp_dir().join(format!("halogen-backup-stream-{}", std::process::id()));
        fs::create_dir_all(root.join("shop")).expect("the disk");
        let archive = File::create(root.join("shop/huge.zip")).expect("an archive");
        archive.set_len(1 << 40).expect("its size");
        let app = Application::configure().for_testing(&root).create();
        let first = app
            .scope(async || {
                let disk = laravel::storage::build(LocalDisk::new(&root)).expect("a disk");
                let download = stream(&disk, "shop/huge.zip", "huge.zip").await.expect("a download");
                let mut response = download.into_response();
                let mut body = std::mem::take(response.body_mut()).into_data_stream();
                tokio::time::timeout(Duration::from_secs(5), body.next()).await
            })
            .await;
        fs::remove_dir_all(&root).expect("the disk is removed");
        let chunk = first.expect("in time").expect("a chunk").expect("that reads");
        assert!((1..1 << 24).contains(&chunk.len()), "{}", chunk.len());
    }
}
