use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Post, Role, User};

/// The HTTP status that the website answers an old link with.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum RedirectStatus {
    /// 301: search engines move the old link's ranking to the new one.
    #[label("301 Moved Permanently")]
    MovedPermanently,
    /// 308: as 301, and a form posted to the old link is posted again.
    #[label("308 Permanent Redirect")]
    PermanentRedirect,
    /// 302: the old link comes back, such as a campaign's.
    #[label("302 Found")]
    Found,
}

impl RedirectStatus {
    /// The status code that the website answers with.
    pub fn code(self) -> u16 {
        match self {
            Self::MovedPermanently => 301,
            Self::PermanentRedirect => 308,
            Self::Found => 302,
        }
    }
}

/// An old link of the website that leads to another, such as a post's before its headline, and with
/// it its slug, changed. The Redirects plugin keeps one for each rename, and editors add their own.
#[model]
pub struct Redirect {
    pub id: i64,
    /// The post whose old link it is, when a rename made it.
    pub post_id: Option<i64>,
    /// The old path, such as `/posts/rust-in-2026`.
    pub from_path: String,
    /// Where it leads, such as `/posts/rust-in-2027`.
    pub to_path: String,
    #[default]
    pub status: RedirectStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub post: BelongsTo<Option<Post>>,
}

halogen::columns!(Redirect);

/// Editors and admins keep the website's links; viewers read them, and writers and moderators have
/// no need of them.
pub struct RedirectPolicy;

#[policy]
impl RedirectPolicy {
    pub fn view_any(user: &User) -> Access {
        match user.role.can_edit() || user.role == Role::Viewer {
            true => Access::allow(),
            false => Access::deny("The editors keep the website's links."),
        }
    }

    pub fn create(user: &User) -> Access {
        keeps_links(user)
    }

    pub fn update(user: &User, _redirect: &Redirect) -> Access {
        keeps_links(user)
    }

    pub fn delete(user: &User, _redirect: &Redirect) -> Access {
        keeps_links(user)
    }
}

/// Editors and admins, who keep the website's links.
fn keeps_links(user: &User) -> Access {
    match user.role.can_edit() {
        true => Access::allow(),
        false => Access::deny("The editors keep the website's links."),
    }
}

#[factory(Redirect)]
pub struct RedirectFactory;

/// An editor's redirect between two paths of the website.
impl RedirectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Redirect> {
        create!(Redirect {
            from_path: format!("/{}", fake.unique().slug()),
            to_path: format!("/{}", fake.slug()),
        })
    }
}
