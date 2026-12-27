use std::pin::Pin;

use halogen::{AbilitySubject, PanelUser};
use laravel::auth::{Access, Authenticatable};
use laravel::hash::PasswordHash;
use laravel::lang;
use serde::{Deserialize, Serialize};

use crate::placement::SLUG;

/// What the plugin asks of the application's user for its Media page, and for the files that a field with
/// [`existing_media`](crate::MediaCollection::existing_media) offers, as `impl MediaUser for User`. Both list the media
/// of every record and every tenant, so answer for the application's own staff, never for a tenant's administrators.
/// Everything else of a record's media field follows the record's own policy.
pub trait MediaUser: PanelUser {
    /// Whether the user sees the Media page, downloads an original from it, and chooses among its files in a field with
    /// [`existing_media`](crate::MediaCollection::existing_media).
    fn can_view_media(&self) -> bool;

    /// Whether the user renames media, regenerates their conversions and deletes them on the Media page.
    fn can_manage_media(&self) -> bool;
}

/// Who sees and changes the Media page's media, as [`MediaUser`] answers.
pub struct MediaPolicy;

impl MediaPolicy {
    /// Opens the Media page.
    pub fn view_any<U: MediaUser>(user: &U) -> Access {
        allow(user.can_view_media(), "You can't see the media library.")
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
        allow(user.can_manage_media(), "You can't change the media library.")
    }
}

/// Whether the request's user may see every media, as the panel answers it for the Media page, after its
/// `authorize_with` hooks.
pub(crate) fn opens_media_page<U: MediaUser>() -> Answer {
    Box::pin(async {
        let Ok(user) = halogen::user::<U>().await else {
            return Ok(false);
        };
        let panel = halogen::panel::<U>().await?;
        for ability in panel.abilities() {
            let AbilitySubject::Resource(slug) = ability.subject() else {
                continue;
            };
            // A cluster's path goes before the page's slug.
            if slug.rsplit('/').next() == Some(SLUG) && ability.ability().name() == "MediaPolicy::view_any" {
                return Ok(panel.allows(&user, &ability).await? == Some(true));
            }
        }
        Ok(false)
    })
}

pub(crate) type Answer = Pin<Box<dyn Future<Output = laravel::Result<bool>> + Send>>;

fn allow(allowed: bool, denial: &str) -> Access {
    if allowed {
        Access::allow()
    } else {
        Access::deny(lang::get!(denial))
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
