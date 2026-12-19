use halogen::i18n::Catalog;
use laravel::auth::Access;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::{RedirectsText, RedirectsUser};

/// The HTTP status that the website answers an old link with.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum RedirectStatus {
    /// 301: search engines move the old link's ranking to the new one.
    #[label(RedirectsText::MovedPermanently)]
    MovedPermanently,
    /// 308: as 301, and a form posted to the old link is posted again.
    #[label(RedirectsText::PermanentRedirect)]
    PermanentRedirect,
    /// 302: the old link comes back, such as a campaign's.
    #[label(RedirectsText::Found)]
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

/// An old link of the website that leads to another, such as a post's before its title, and with it
/// its slug, changed. The plugin keeps one for each rename, and editors add their own.
#[model]
pub struct Redirect {
    pub id: i64,
    /// The key of the post whose old link it is, when a rename made it.
    pub post_id: Option<i64>,
    /// The old path, such as `/posts/rust-in-2026`.
    pub from_path: String,
    /// Where it leads, such as `/posts/rust-in-2027`.
    pub to_path: String,
    #[default]
    pub status: RedirectStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The users who keep the website's links add, change and remove redirects, and those who read them
/// list them, as the application's [`RedirectsUser`] says. Its methods are generic functions, which
/// laravel-rust's `Ability` takes for any user of the trait.
pub struct RedirectPolicy;

impl RedirectPolicy {
    pub fn view_any<U: RedirectsUser>(user: &U) -> Access {
        if user.can_read_links() {
            Access::allow()
        } else {
            Access::deny(RedirectsText::KeptByEditors.message())
        }
    }

    pub fn create<U: RedirectsUser>(user: &U) -> Access {
        keeps_links(user)
    }

    pub fn update<U: RedirectsUser>(user: &U, _redirect: &Redirect) -> Access {
        keeps_links(user)
    }

    pub fn delete<U: RedirectsUser>(user: &U, _redirect: &Redirect) -> Access {
        keeps_links(user)
    }
}

fn keeps_links<U: RedirectsUser>(user: &U) -> Access {
    if user.can_keep_links() {
        Access::allow()
    } else {
        Access::deny(RedirectsText::KeptByEditors.message())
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
