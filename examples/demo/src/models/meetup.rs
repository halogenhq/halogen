use std::collections::BTreeMap;

use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{HasMany, model};
use laravel::time::{Timestamp, civil};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{AgendaItem, User};

/// Whom a meetup is for, which its form's checkboxes offer.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    Beginners,
    Experts,
    Students,
    Teams,
}

/// A speaker at a meetup: an item of the meetup form's repeater.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct Speaker {
    pub name: String,
    /// What the speaker talks about.
    pub topic: String,
    /// How long the talk takes, in minutes.
    pub minutes: i32,
    /// How to reach the speaker, which only a keynote speaker must give.
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub keynote: bool,
}

/// A heading that opens a part of a meetup's agenda: a block of the meetup form's builder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct HeadingBlock {
    pub content: String,
}

/// A talk on a meetup's agenda: a block of the meetup form's builder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct TalkBlock {
    pub title: String,
    /// How long the talk takes, in minutes.
    pub minutes: i32,
    #[serde(default)]
    pub speaker: Option<String>,
}

/// What happens at a meetup, in order: the blocks of the meetup form's builder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Blocks)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum AgendaBlock {
    Heading(HeadingBlock),
    Talk(TalkBlock),
}

/// A community meetup, whose form shows the choice, tag, key-value, color and time inputs, laid
/// out in groups and a fieldset.
#[model]
pub struct Meetup {
    pub id: i64,
    pub title: String,
    /// One of `talk`, `workshop` and `social`: the meetup form's toggle buttons.
    #[default]
    pub kind: String,
    /// The meetup's color on the calendar, as hex.
    pub color: Option<String>,
    #[default]
    pub topics: Json<Vec<String>>,
    /// Search keywords, joined by commas.
    pub keywords: Option<String>,
    /// Practical details, such as the venue, by name.
    #[default]
    pub details: Json<BTreeMap<String, String>>,
    /// Whom the meetup is for: some of the meetup form's checkboxes.
    #[default]
    pub audiences: Json<Vec<Audience>>,
    pub starts_at: civil::Time,
    pub ends_at: Option<civil::Time>,
    #[default]
    pub online: bool,
    /// Where an online meetup streams, which only an online meetup's form shows and requires.
    pub stream_url: Option<String>,
    /// How hard the meetup is: one of the meetup form's grouped options, `open` for anyone.
    #[default]
    pub level: String,
    /// The languages the meetup is held in, one to three.
    #[default]
    pub languages: Json<Vec<String>>,
    #[default]
    pub paid: bool,
    /// The meetup's description as HTML, with its images on the `local` disk, which the meetup form's
    /// rich editor writes.
    pub description: Option<String>,
    /// The organisers' notes in Markdown, stored as written, which the meetup form's Markdown editor writes.
    pub notes: Option<String>,
    /// Who speaks, in the order they take the stage: the meetup form's repeater.
    #[default]
    pub speakers: Json<Vec<Speaker>>,
    /// What happens, in order: the meetup form's builder.
    #[default]
    pub agenda: Json<Vec<AgendaBlock>>,
    /// Where the meetup takes place, as `{ "lat": .., "lng": .. }`: the meetup form's map picker, a
    /// component of the demo's asset module.
    pub location: Option<Json<Value>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    /// The meetup's agenda, in order: the meetup form's has-many repeater.
    #[has_many]
    pub agenda_items: HasMany<AgendaItem>,
}

halogen::columns!(Meetup);

pub struct MeetupPolicy;

#[policy]
impl MeetupPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _meetup: &Meetup) -> bool {
        true
    }

    pub fn delete(_user: &User, _meetup: &Meetup) -> bool {
        true
    }
}
