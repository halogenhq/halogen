use halogen::PanelUser;
use laravel::auth::Access;
use laravel::lang;

use crate::Archive;

/// What the plugin asks of the application's user, as `impl BackupUser for User`. A backup holds the
/// data of every tenant, so answer for the application's own staff, never for a tenant's
/// administrators.
pub trait BackupUser: PanelUser {
    /// Whether the user sees the backups, their health and why a run failed.
    fn can_view_backups(&self) -> bool;

    /// Whether the user makes a backup and deletes an archive.
    fn can_manage_backups(&self) -> bool;

    /// Whether the user downloads an archive, which is the whole database and the application's files.
    fn can_download_backups(&self) -> bool;
}

/// Who sees, makes, deletes and downloads the backups, as [`BackupUser`] answers.
pub struct BackupPolicy;

impl BackupPolicy {
    /// Opens the page.
    pub fn view_any<U: BackupUser>(user: &U) -> Access {
        allow(user.can_view_backups(), "You can't see the application's backups.")
    }

    /// Shows an archive in the list.
    pub fn view<U: BackupUser, R>(user: &U, _record: &R) -> Access {
        Self::view_any(user)
    }

    /// A run makes an archive, never a form.
    pub fn create<U: BackupUser>(_user: &U) -> bool {
        false
    }

    /// Nobody edits an archive.
    pub fn update<U: BackupUser, R>(_user: &U, _record: &R) -> bool {
        false
    }

    /// Deletes an archive, but for the newest of its destination.
    pub fn delete<U: BackupUser>(user: &U, archive: &Archive) -> Access {
        if archive.is_newest {
            return Access::deny(lang::get!("It is the newest archive of its destination."));
        }
        Self::manage(user)
    }

    /// Makes a backup.
    pub fn manage<U: BackupUser>(user: &U) -> Access {
        allow(user.can_manage_backups(), "You can't change the application's backups.")
    }

    /// Downloads an archive.
    pub fn download<U: BackupUser>(user: &U) -> Access {
        allow(
            user.can_download_backups(),
            "You can't download the application's backups.",
        )
    }
}

fn allow(allowed: bool, denial: &str) -> Access {
    if allowed {
        Access::allow()
    } else {
        Access::deny(lang::get!(denial))
    }
}
