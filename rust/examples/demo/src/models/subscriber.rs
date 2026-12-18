use halogen::i18n::Catalog;
use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Publication, Records, Role, User};

/// The newsletter's editions, which a reader subscribes to.
pub const EDITIONS: [(&str, &str); 4] = [
    ("weekly", "The Weekly Forge"),
    ("releases", "Release notes"),
    ("events", "Meetups and events"),
    ("careers", "Careers"),
];

/// Where a reader is in the double opt-in, and after it.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum SubscriberStatus {
    /// Hasn't opened the confirmation email yet.
    #[label(Records::SubscriberPending)]
    Pending,
    #[label(Records::SubscriberSubscribed)]
    Subscribed,
    #[label(Records::SubscriberUnsubscribed)]
    Unsubscribed,
    /// Their address no longer takes mail.
    #[label(Records::SubscriberBounced)]
    Bounced,
}

/// What an issue's editor's note fills in for each reader it greets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum SubscriberTag {
    FirstName,
    Email,
}

/// A reader of the newsletter.
#[model]
pub struct Subscriber {
    pub id: i64,
    /// The title whose newsletter the reader subscribes to.
    pub publication_id: i64,
    pub email: String,
    pub first_name: String,
    pub last_name: Option<String>,
    #[default]
    pub status: SubscriberStatus,
    /// The editions they read, keys of `EDITIONS`.
    #[default]
    pub interests: Json<Vec<String>>,
    /// The language of their newsletter, `en` or `vi`.
    #[default]
    pub locale: String,
    /// Where they subscribed: `panel`, `import` or `website`.
    #[default]
    pub source: String,
    /// When they confirmed their address.
    pub confirmed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub publication: BelongsTo<Publication>,
}

impl Subscriber {
    /// What `tag` reads for this reader.
    pub fn merge_tag(&self, tag: SubscriberTag) -> &str {
        match tag {
            SubscriberTag::FirstName => &self.first_name,
            SubscriberTag::Email => &self.email,
        }
    }
}

/// The community team, the editors and admins manage the audience. Writers and viewers don't see
/// subscribers: readers' addresses are private.
pub struct SubscriberPolicy;

#[policy]
impl SubscriberPolicy {
    pub fn view_any(user: &User) -> Access {
        manages(user)
    }

    pub fn view(user: &User, _subscriber: &Subscriber) -> bool {
        user.role.can_moderate()
    }

    pub fn create(user: &User) -> Access {
        manages(user)
    }

    pub fn update(user: &User, _subscriber: &Subscriber) -> Access {
        manages(user)
    }

    pub fn delete(user: &User, _subscriber: &Subscriber) -> Access {
        manages(user)
    }

    /// The mailing list leaves the panel for the mailing service and the sponsors alone, which the
    /// admins and the moderators deal with.
    pub fn export(user: &User) -> Access {
        match user.role {
            Role::Admin | Role::Moderator => Access::allow(),
            _ => Access::deny(Records::ExportMailingList.message()),
        }
    }
}

fn manages(user: &User) -> Access {
    if user.role.can_moderate() {
        Access::allow()
    } else {
        Access::deny(Records::AddressesPrivate.message())
    }
}

#[factory(Subscriber)]
pub struct SubscriberFactory;

/// A confirmed reader of the weekly edition, from the website.
impl SubscriberFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Subscriber> {
        create!(Subscriber {
            publication: Publication::factory(),
            email: fake.unique().email(),
            first_name: fake.first_name(),
            last_name: fake.last_name(),
            status: SubscriberStatus::Subscribed,
            interests: vec!["weekly".to_owned()],
            source: "website",
            confirmed_at: laravel::now(),
        })
    }

    pub fn status(self, status: SubscriberStatus) -> Self {
        self.state(move |subscriber, _| subscriber.status(status))
    }
}
