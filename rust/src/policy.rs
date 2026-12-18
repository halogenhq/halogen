use halogen::PanelUser;
use halogen::i18n::Catalog;
use laravel::auth::{Access, Authenticatable};
use laravel::hash::PasswordHash;
use serde::{Deserialize, Serialize};

use crate::text::MediaLibraryText;

/// What the plugin asks of the application's user for its Media page, as `impl MediaUser for User`. The page lists the
/// media of every record and every tenant, so answer for the application's own staff, never for a tenant's
/// administrators. A record's media field follows the record's own policy instead.
pub trait MediaUser: PanelUser {
    /// Whether the user sees the Media page and downloads an original from it.
    fn can_view_media(&self) -> bool;

    /// Whether the user renames media, regenerates their conversions and deletes them on the Media page.
    fn can_manage_media(&self) -> bool;
}

/// Who sees and changes the Media page's media, as [`MediaUser`] answers.
pub struct MediaPolicy;

impl MediaPolicy {
    /// Opens the Media page.
    pub fn view_any<U: MediaUser>(user: &U) -> Access {
        allow(user.can_view_media(), MediaLibraryText::CantView)
    }

    /// Shows a media in the list.
    pub fn view<U: MediaUser, R>(user: &U, _media: &R) -> Access {
        Self::view_any(user)
    }

    /// A record's form adds media, never the Media page.
    pub fn create<U: MediaUser>(_user: &U) -> bool {
        false
    }

    /// The Media page renames a media through its action, and has no form.
    pub fn update<U: MediaUser, R>(_user: &U, _media: &R) -> bool {
        false
    }

    /// Deletes a media with its files.
    pub fn delete<U: MediaUser, R>(user: &U, _media: &R) -> Access {
        Self::manage(user)
    }

    /// Renames a media and regenerates its conversions.
    pub fn manage<U: MediaUser>(user: &U) -> Access {
        allow(user.can_manage_media(), MediaLibraryText::CantManage)
    }
}

fn allow(allowed: bool, denial: MediaLibraryText) -> Access {
    if allowed {
        Access::allow()
    } else {
        Access::deny(denial.message())
    }
}

/// The user whom the plugin directory's check signs in, who sees and changes the media.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CheckUser {
    pub id: i64,
}

impl Authenticatable for CheckUser {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl MediaUser for CheckUser {
    fn can_view_media(&self) -> bool {
        true
    }

    fn can_manage_media(&self) -> bool {
        true
    }
}
