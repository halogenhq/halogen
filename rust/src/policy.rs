use halogen::PanelUser;
use laravel::auth::Access;

use crate::Backup;

/// What the plugin asks of the application's user, as `impl BackupUser for User`. A backup holds the
/// data of every tenant, so answer for the application's own staff, never for a tenant's
/// administrators.
pub trait BackupUser: PanelUser {
    /// Whether the user sees the backups, their health and why a run failed.
    fn can_view_backups(&self) -> bool;

    /// Whether the user makes a backup and deletes one.
    fn can_manage_backups(&self) -> bool;

    /// Whether the user downloads a backup, which is the whole database and the application's files.
    fn can_download_backups(&self) -> bool;
}

/// Who sees, makes, deletes and downloads the backups, as [`BackupUser`] answers.
pub struct BackupPolicy;

impl BackupPolicy {
    /// Opens the list.
    pub fn view_any<U: BackupUser>(user: &U) -> Access {
        allow(user.can_view_backups(), "You can't see the application's backups.")
    }

    /// Shows a backup in the list.
    pub fn view<U: BackupUser, R>(user: &U, _record: &R) -> Access {
        Self::view_any(user)
    }

    /// A run makes a backup, never a form.
    pub fn create<U: BackupUser>(_user: &U) -> bool {
        false
    }

    /// Nobody edits a backup.
    pub fn update<U: BackupUser, R>(_user: &U, _record: &R) -> bool {
        false
    }

    /// Deletes a backup, but for the last one of its destination.
    pub fn delete<U: BackupUser>(user: &U, backup: &Backup) -> Access {
        if backup.is_newest {
            return Access::deny("It is the last backup of its destination.");
        }
        Self::manage(user)
    }

    /// Makes a backup.
    pub fn manage<U: BackupUser>(user: &U) -> Access {
        allow(user.can_manage_backups(), "You can't change the application's backups.")
    }

    /// Downloads a backup.
    pub fn download<U: BackupUser>(user: &U) -> Access {
        allow(
            user.can_download_backups(),
            "You can't download the application's backups.",
        )
    }
}

fn allow(allowed: bool, denial: &'static str) -> Access {
    if allowed { Access::allow() } else { Access::deny(denial) }
}
