use std::collections::BTreeMap;

use halogen_tags::spatie_tags::{HasTags, Tag};
use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::lang;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, MorphMany, create, factory, model};
use laravel::time::{Dates, Timestamp, ToSpan, Unit};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{AgendaItem, Issue, User, Venue};

/// What happens at a meetup, with the color and icon of its button in the form, named from the staff's catalog.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasColor,
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum MeetupKind {
    #[label("Talk")]
    #[color(Primary)]
    #[icon(Presentation)]
    Talk,
    #[label("Workshop")]
    #[color(Warning)]
    #[icon(Hammer)]
    Workshop,
    #[label("Social")]
    #[color(Success)]
    #[icon(Coffee)]
    Social,
}

/// How much a meetup expects its audience to know, named from the staff's catalog.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Anyone.
    #[label("Open to all")]
    Open,
    #[label("Beginner")]
    Beginner,
    #[label("Intermediate")]
    Intermediate,
    #[label("Advanced")]
    Advanced,
    /// By invitation only.
    #[label("Masterclass")]
    Masterclass,
}

/// Whom a meetup is for.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasDescription,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    #[label("Beginners")]
    #[description("New to the topic")]
    Beginners,
    #[label("Experts")]
    #[description("Shipping it in production")]
    Experts,
    #[label("Students")]
    Students,
    #[label("Teams")]
    Teams,
}

/// A guest speaker at a meetup, who has no account.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct Speaker {
    pub name: String,
    /// What the speaker talks about.
    pub topic: String,
    /// How long the talk takes.
    pub minutes: i32,
    /// How to reach the speaker, which a keynote speaker leaves.
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub keynote: bool,
    /// The speaker's GitHub user name.
    #[serde(default)]
    pub github: Option<String>,
    /// The path of the speaker's photo on the public disk, which the event page shows.
    #[serde(default)]
    pub headshot: Option<String>,
}

/// A community meetup: a talk, a workshop or a social evening, at a venue or online.
#[model]
pub struct Meetup {
    pub id: i64,
    /// Where the meetup takes place: none for an online meetup.
    pub venue_id: Option<i64>,
    pub title: String,
    #[default]
    pub kind: MeetupKind,
    #[default]
    pub level: Level,
    pub starts_at: Timestamp,
    pub ends_at: Option<Timestamp>,
    /// When registration closes, by the start.
    pub registration_closes_at: Option<Timestamp>,
    #[default]
    pub online: bool,
    /// Where an online meetup streams, an HTTPS link.
    pub stream_url: Option<String>,
    /// The RTMP key of the stream, which is written but never sent back to the browser.
    #[serde(skip)]
    pub stream_key: Option<String>,
    /// How many people may register: unlimited when empty.
    pub capacity: Option<i32>,
    /// The seats kept for sponsors, out of the capacity.
    #[default]
    pub reserved_seats: i32,
    #[default]
    pub paid: bool,
    /// The entry price of a paid meetup, in VND.
    pub price: Option<i64>,
    /// The hashtags that the meetup's announcements carry, one word each.
    #[default]
    pub hashtags: Json<Vec<String>>,
    /// The event page's meta keywords, joined by commas.
    pub keywords: Option<String>,
    /// The languages the meetup is held in, such as `vi` and `en`.
    #[default]
    pub languages: Json<Vec<String>>,
    #[default]
    pub audiences: Json<Vec<Audience>>,
    /// The short public blurb, as TipTap JSON.
    pub description: Option<Value>,
    /// The paths of the speakers' decks on the `public` disk, as PDFs, after the meetup.
    #[default]
    pub slides: Json<Vec<String>>,
    /// The names that the decks had on the speakers' computers, by path, which the downloads keep.
    #[default]
    pub slide_names: Json<BTreeMap<String, String>>,
    /// The guest speakers, in the order they take the stage.
    #[default]
    pub speakers: Json<Vec<Speaker>>,
    /// When the organisers called the meetup off: none while it goes ahead.
    pub cancelled_at: Option<Timestamp>,
    /// Why the meetup was called off, which its event page tells the registrants.
    pub cancellation_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub venue: BelongsTo<Option<Venue>>,
    /// The programme, in order, which the meetup form writes.
    #[has_many]
    pub agenda_items: HasMany<AgendaItem>,
    /// The newsletter's issues that lead with the meetup.
    #[morph_many(Issue::lead)]
    pub issues: MorphMany<Issue>,
}

impl Meetup {
    /// Whether the evening took place in a venue's room, which the organisers hand back.
    pub fn has_used_its_room(&self) -> bool {
        self.venue_id.is_some() && self.cancelled_at.is_none() && self.starts_at <= Timestamp::now()
    }
}

/// The community team organises meetups; everyone reads them. The agenda is the editors' (see
/// `AgendaItemPolicy`), so a meetup goes only with a programme its deleter may remove.
pub struct MeetupPolicy;

#[policy]
impl MeetupPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        organises(user)
    }

    pub fn update(user: &User, _meetup: &Meetup) -> Access {
        organises(user)
    }

    /// Next month's meetup follows one that went ahead, so one that was called off has no copy.
    pub fn replicate(_user: &User, meetup: &Meetup) -> bool {
        meetup.cancelled_at.is_none()
    }

    /// Deleting a meetup deletes its agenda with it, so it asks what removing each slot asks: the
    /// editors set the programme, and a confirmed slot is never removed.
    pub async fn delete(user: &User, meetup: &Meetup) -> laravel::Result<Access> {
        let access = organises(user);
        if !access.allowed() {
            return Ok(access);
        }
        let agenda = AgendaItem::query().filter(AgendaItem::meetup_id.eq(meetup.id));
        if agenda.clone().filter(AgendaItem::confirmed.eq(true)).exists().await? {
            return Ok(Access::deny(
                "Its agenda has a confirmed slot, which can't be removed, only rescheduled",
            ));
        }
        if !user.role.can_edit() && agenda.exists().await? {
            return Ok(Access::deny(
                "The editors set the programme: they clear its agenda first",
            ));
        }
        Ok(Access::allow())
    }
}

impl MeetupPolicy {
    /// The editors name a new topic, as they keep the posts' taxonomy, and the community team chooses among those that
    /// exist.
    pub fn create_topics(user: &User) -> Access {
        if user.role.can_edit() {
            Access::allow()
        } else {
            Access::deny("The editors name the topics.")
        }
    }

    /// A caretaker's signature stands. The editors clear one that was given for the wrong evening.
    pub fn clear_room_return(user: &User, _meetup: &Meetup) -> bool {
        user.role.can_edit()
    }
}

/// A meetup's topics are Spatie's tags of the type `topic`, which the Tags plugin writes.
impl HasTags for Meetup {
    type Tag = Tag;
}

fn organises(user: &User) -> Access {
    if user.role.can_moderate() {
        Access::allow()
    } else {
        Access::deny(lang::get!("The community team organises meetups"))
    }
}

#[factory(Meetup)]
pub struct MeetupFactory;

/// An in-person talk in Vietnamese a week from now, on the quarter hour that venues book by, for
/// three hours.
impl MeetupFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Meetup> {
        let starts_at = laravel::now()
            .plus(1.week())
            .timestamp()
            .round((Unit::Minute, 15))
            .expect("a week from now rounds to a quarter hour");
        create!(Meetup {
            title: fake.sentence(),
            starts_at: starts_at,
            ends_at: starts_at + 3.hours(),
            languages: vec!["vi".to_owned()],
        })
    }
}
