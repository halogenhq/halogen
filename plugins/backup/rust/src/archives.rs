use std::cmp::Ordering;

use halogen::store::{Capability, RecordStore};
use halogen::table::{SortDirection, SourcePage, SourceQuery, TableSource};
use hmac::{Hmac, KeyInit, Mac};
use laravel::lang;
use laravel::storage::Disk;
use laravel::time::Timestamp;
use serde::Serialize;
use sha2::Sha256;
use spatie_backup::commands::BackupManager;
use spatie_backup::monitor::BackupDestinationStatus;
use tokio::sync::Mutex;

use crate::BackupUser;
use crate::destinations::{self, destinations};

/// An archive on a disk, as it was read.
#[derive(halogen::Row, Serialize, Clone, Debug)]
pub struct Archive {
    /// A hash of the disk and the path under the application's key.
    #[row(key)]
    pub id: String,
    /// The file's name.
    pub name: String,
    /// The backup's name, the directory of its archives.
    pub backup: String,
    pub disk: String,
    pub size: i64,
    pub made_at: Timestamp,
    /// Whether it is the newest of its destination.
    pub is_newest: bool,
    #[serde(skip)]
    stored: spatie_backup::Backup,
}

impl Archive {
    /// Streams the archive from its disk, without reading it into memory.
    pub(crate) async fn stream(&self) -> laravel::Result<laravel::storage::ReadFile> {
        Ok(self.stored.stream(&disk(&self.disk).await?).await?)
    }

    async fn delete(&self) -> laravel::Result<()> {
        Ok(self.stored.delete(&disk(&self.disk).await?).await?)
    }
}

// The disk that laravel-backup reads, which may be one of its own settings rather than the application's.
async fn disk(name: &str) -> laravel::Result<Disk> {
    let manager = laravel::resolve::<Mutex<BackupManager>>().await?;
    Ok(manager.lock().await.storage.disk(name)?)
}

fn archives(statuses: Vec<BackupDestinationStatus>) -> laravel::Result<Vec<Archive>> {
    let mut archives = Vec::new();
    for status in statuses {
        for (index, stored) in status.backups.iter().enumerate() {
            archives.push(Archive {
                id: id_of(&status.disk_name, &stored.path)?,
                name: stored.path.rsplit('/').next().unwrap_or(&stored.path).to_owned(),
                backup: status.backup_name.clone(),
                disk: status.disk_name.clone(),
                size: i64::try_from(stored.size_in_bytes)?,
                made_at: Timestamp::from_millisecond(stored.date.timestamp_millis())?,
                is_newest: index == 0,
                stored: stored.clone(),
            });
        }
    }
    Ok(archives)
}

fn id_of(disk: &str, path: &str) -> laravel::Result<String> {
    let app = &laravel::config().app;
    let Some(key) = &app.key else {
        return Err(laravel::Error::msg(
            "the application has no `APP_KEY`: run `key:generate`",
        ));
    };
    let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes()).expect("HMAC takes a key of any length");
    mac.update(format!("{disk}:{path}").as_bytes());
    Ok(hex::encode(mac.finalize().into_bytes()))
}

/// The archives of every monitored destination.
pub struct Archives;

impl<U: BackupUser> TableSource<U> for Archives {
    type Row = Archive;

    const SORTABLE: &'static [&'static str] = &["id", "name", "disk", "size", "made_at"];
    const SEARCHABLE: bool = true;

    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<Archive>> {
        let search = query.search.as_deref().unwrap_or_default().to_lowercase();
        let mut found = archives(destinations().await?)?;
        found.retain(|archive| {
            [&archive.name, &archive.backup, &archive.disk]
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

impl<U: BackupUser> RecordStore<U> for Archives {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete, Capability::Exists];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<Archive>> {
        Ok(archives(destinations().await?)?
            .into_iter()
            .find(|archive| archive.id == key))
    }

    // Whoever may list the archives finds every one, so one that `find` doesn't give is gone.
    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        Ok(archives(destinations().await?)?.iter().any(|archive| archive.id == key))
    }

    // The disks say which archive is the newest now, whatever the list showed.
    async fn delete(&self, key: &str, _user: &U) -> laravel::Result<()> {
        let fresh = archives(destinations::read().await?)?;
        let Some(archive) = fresh.into_iter().find(|archive| archive.id == key) else {
            return Err(laravel::abort(404));
        };
        if archive.is_newest {
            return Err(laravel::abort_with(
                409,
                lang::get!("It is the newest archive of its destination."),
            ));
        }
        archive.delete().await?;
        destinations::forget().await
    }
}
