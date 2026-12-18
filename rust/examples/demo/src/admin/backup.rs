//! The magazine's side of the Backup plugin (`halogen-backup`, from a repository of its own): the database
//! and the published covers and portraits, archived each night on a disk of their own, which the admins
//! download when the host loses the server.

use halogen_backup::spatie_backup::Config as BackupConfig;
use halogen_backup::{Backup, BackupUser};
use laravel::config::Config;
use laravel::config::filesystems::LocalDisk;

use crate::admin::navigation::Desk;
use crate::models::User;

/// The admins, who answer for the magazine's data.
impl BackupUser for User {
    fn can_view_backups(&self) -> bool {
        self.is_admin()
    }

    fn can_manage_backups(&self) -> bool {
        self.is_admin()
    }

    fn can_download_backups(&self) -> bool {
        self.is_admin()
    }
}

/// Its page is an item of the Administration desk of its own, as Health's is, so that the sidebar counts
/// a destination that missed its night's archive.
pub fn backup() -> Backup {
    Backup::default().navigation_group(Desk::Administration)
}

/// The database and the `public` disk's covers and portraits, archived on the `backups` disk, of which
/// `backup:monitor` expects an archive a day. The private disk holds what waits for a save and the
/// subscribers' workbooks, which leave it within days.
pub fn configure(config: &mut Config) {
    config
        .filesystems
        .add_disk("backups", LocalDisk::new("storage/app/backups"));
    let backup = config.section_mut::<BackupConfig>();
    backup.backup.name = "the-forge".into();
    backup.backup.source.files.include = vec!["storage/app/public".into()];
    backup.backup.destination.disks = vec!["backups".into()];
    backup.monitor_backups[0].name = "the-forge".into();
    backup.monitor_backups[0].disks = vec!["backups".into()];
}
