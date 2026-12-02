use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::User;

/// A notice for everyone or for one team, whose form shows field conditions that depend on the
/// defaults of other fields.
#[model]
pub struct Announcement {
    pub id: i64,
    pub title: String,
    /// `everyone`, or `team` for the members of `team` only.
    #[default]
    pub audience: String,
    pub team: Option<String>,
    #[default]
    pub pinned: bool,
    pub pinned_until: Option<Timestamp>,
    /// Counts the saves, so that a save from a page that an earlier save overtook is a conflict.
    #[default]
    pub lock_version: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

halogen::columns!(Announcement);

pub struct AnnouncementPolicy;

#[policy]
impl AnnouncementPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _announcement: &Announcement) -> bool {
        true
    }

    pub fn delete(_user: &User, _announcement: &Announcement) -> bool {
        true
    }
}
