use laravel::auth::Access;
use laravel::db::{self, AssertSqlSafe};
use laravel::lang;
use laravel::model::{Faker, IntoCreate, Model, create, factory, model, update};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::{RedirectsUser, paths};

/// How long a redirect lasts.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum RedirectStatus {
    /// 301: search engines move the old address's ranking to the other one.
    #[label("Permanent (301)")]
    Permanent,
    /// 302: the old address comes back, such as a campaign's.
    #[label("Temporary (302)")]
    Temporary,
}

impl RedirectStatus {
    /// The status code that the website answers with.
    pub fn code(self) -> u16 {
        match self {
            Self::Permanent => 301,
            Self::Temporary => 302,
        }
    }
}

/// An address of the website that leads to another: one that a renamed record left behind, or one that
/// somebody added.
#[model(table = "halogen_redirects")]
pub struct Redirect {
    pub id: i64,
    /// The morph name of the record whose old address it is, or none for a redirect added by hand.
    pub owner_type: Option<String>,
    /// The key of that record.
    pub owner_id: Option<String>,
    /// The old path, such as `/blog/rust-in-2026`, or a section of the website, such as `/blog/*`.
    pub from_path: String,
    /// Where it leads: a path, or an address of one of the plugin's
    /// [`external_origins`](crate::Redirects::external_origins).
    pub to_path: String,
    #[default]
    pub status: RedirectStatus,
    /// How many visits it answered.
    #[default]
    pub hits: i64,
    pub last_hit_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Redirect {
    /// The redirects that `record` keeps from its renames, oldest first.
    pub async fn of<M: Model>(record: &M) -> laravel::Result<Vec<Self>> {
        Self::of_key::<M>(&M::META.key.get(record).to_string()).await
    }

    /// The redirects that the record of `M` whose key is `key` keeps from its renames, oldest first.
    pub async fn of_key<M: Model>(key: &str) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::owner_type.eq(M::META.morph))
            .filter(Self::owner_id.eq(key))
            .order_by(Self::id.asc())
            .get()
            .await
    }

    /// Moves the redirects that lead here on to where this one leads, and forgets the missing pages that it answers.
    pub(crate) async fn settle(&self) -> laravel::Result<()> {
        let is_section = paths::section_of(&self.from_path).is_some();
        if self.status == RedirectStatus::Permanent && !is_section {
            let leading_here = Self::query()
                .filter(Self::to_path.eq(&self.from_path))
                .filter(Self::id.ne(self.id));
            update!(leading_here {
                to_path: self.to_path.as_str()
            })
            .await?;
        }
        MissingPage::forget(&self.from_path).await
    }
}

/// An address that visitors asked for and that the website has no page at.
#[model(table = "halogen_missing_pages")]
pub struct MissingPage {
    pub id: i64,
    pub path: String,
    /// How many visits asked for it, at least.
    #[default]
    pub hits: i64,
    /// The page that a visitor came from: one of the website's own, or else the first that a browser named.
    pub linked_from: Option<String>,
    /// Whether a page of the website itself links to it.
    #[default]
    pub has_own_link: bool,
    pub first_seen_at: Timestamp,
    pub last_seen_at: Timestamp,
    pub ignored_at: Option<Timestamp>,
}

impl MissingPage {
    /// Forgets the pages that a redirect from `from` answers.
    pub(crate) async fn forget(from: &str) -> laravel::Result<()> {
        let answered = match paths::section_of(from) {
            Some(section) => {
                let under = format!("{section}/");
                // PostgreSQL's `substr` takes no `bigint`, which a bound number is.
                let length = db::expr(db::raw!(AssertSqlSafe(under.chars().count().to_string())));
                let path = Self::path;
                // `starts_with` ignores case on SQLite, as `like` does there.
                path.eq(section) | db::raw!("substr({path}, 1, {length}) = {under}")
            }
            None => Self::path.eq(from),
        };
        Self::query().filter(answered).delete().await?;
        Ok(())
    }
}

/// Who sees the redirects and who changes them, as [`RedirectsUser`] answers.
pub struct RedirectPolicy;

impl RedirectPolicy {
    pub fn view_any<U: RedirectsUser>(user: &U) -> Access {
        sees(user)
    }

    pub fn create<U: RedirectsUser>(user: &U) -> Access {
        manages(user)
    }

    pub fn update<U: RedirectsUser>(user: &U, _redirect: &Redirect) -> Access {
        manages(user)
    }

    pub fn delete<U: RedirectsUser>(user: &U, _redirect: &Redirect) -> Access {
        manages(user)
    }
}

/// Who sees the missing pages and who answers them, as [`RedirectsUser`] answers. Only a visit adds one.
pub struct MissingPagePolicy;

impl MissingPagePolicy {
    pub fn view_any<U: RedirectsUser>(user: &U) -> Access {
        sees(user)
    }

    pub fn create<U: RedirectsUser>(_user: &U) -> bool {
        false
    }

    /// Ignores a page, and shows an ignored one again.
    pub fn update<U: RedirectsUser>(user: &U, _page: &MissingPage) -> Access {
        manages(user)
    }

    pub fn delete<U: RedirectsUser>(user: &U, _page: &MissingPage) -> Access {
        manages(user)
    }
}

fn sees<U: RedirectsUser>(user: &U) -> Access {
    if user.can_view_redirects() {
        Access::allow()
    } else {
        Access::deny(lang::get!("You can't see the redirects."))
    }
}

fn manages<U: RedirectsUser>(user: &U) -> Access {
    if user.can_manage_redirects() {
        Access::allow()
    } else {
        Access::deny(lang::get!("You can't change the redirects."))
    }
}

/// A redirect added by hand, between two paths of the website.
#[factory(Redirect)]
pub struct RedirectFactory;

impl RedirectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Redirect> {
        create!(Redirect {
            from_path: format!("/{}", fake.unique().slug()),
            to_path: format!("/{}", fake.slug()),
        })
    }
}

/// A missing page that somebody asked for once.
#[factory(MissingPage)]
pub struct MissingPageFactory;

impl MissingPageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MissingPage> {
        create!(MissingPage {
            path: format!("/{}", fake.unique().slug()),
            hits: 1,
            first_seen_at: laravel::now(),
            last_seen_at: laravel::now(),
        })
    }
}
