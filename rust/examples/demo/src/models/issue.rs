use halogen::i18n::Catalog;
use halogen_translatable::spatie_translatable::{self, HasTranslations};
use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, MorphTo, MorphType, create, factory, model, morph};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::models::{Meetup, Post, Publication, Records, User};

/// Where an issue is on its way to the readers.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum IssueStatus {
    #[label(Records::IssueStatusDraft)]
    Draft,
    /// Goes out at its `send_at`.
    #[label(Records::IssueStatusScheduled)]
    Scheduled,
    #[label(Records::IssueStatusSent)]
    Sent,
}

/// A heading that opens a part of an issue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct HeadingBlock {
    pub content: String,
}

/// A story the issue links to, usually one of the magazine's posts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct StoryBlock {
    /// The magazine's post that the story is, if it is one.
    #[serde(default)]
    pub post_id: Option<i64>,
    pub title: String,
    pub summary: String,
    pub url: String,
}

/// A sponsor's message, which pays for the issue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct SponsorBlock {
    pub name: String,
    pub url: String,
    pub blurb: String,
    /// The path of the sponsor's logo on the public disk.
    #[serde(default)]
    pub logo: Option<String>,
}

/// The blocks an issue is composed from, in order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Blocks)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum IssueSection {
    Heading(HeadingBlock),
    Story(StoryBlock),
    Sponsor(SponsorBlock),
}

/// What an issue leads with: one of the magazine's posts, or the meetup that comes up.
#[expect(clippy::large_enum_variant, reason = "a morph's variants hold the models themselves")]
#[morph]
pub enum Leadable {
    Post(Post),
    Meetup(Meetup),
}

/// An issue of the newsletter, composed in the panel and sent to the subscribers.
#[model]
pub struct Issue {
    pub id: i64,
    /// The title that the issue belongs to.
    pub publication_id: i64,
    /// The issue's number, which it keeps once created.
    pub number: i32,
    pub subject: String,
    /// The line that email clients show after the subject, in each language that readers take the
    /// newsletter in, as `{"en": "..", "vi": ".."}`.
    pub preheader: Option<Json<Value>>,
    pub lead_type: Option<MorphType<Leadable>>,
    pub lead_id: Option<i64>,
    /// The editor's note that opens the issue, in HTML, which greets each reader through its merge
    /// tags.
    pub intro: Option<String>,
    #[default]
    pub sections: Json<Vec<IssueSection>>,
    /// Whether the email reports when it's opened.
    #[default]
    pub track_opens: bool,
    #[default]
    pub status: IssueStatus,
    /// When a scheduled issue goes out.
    pub send_at: Option<Timestamp>,
    pub sent_at: Option<Timestamp>,
    /// The readers whom a sent issue goes to.
    pub readers: Option<i32>,
    /// The readers whose email has left so far.
    pub reached: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub publication: BelongsTo<Publication>,
    /// None once its post or its meetup is deleted.
    #[morph_to]
    pub lead: MorphTo<Option<Leadable>>,
}

impl HasTranslations for Issue {
    const TRANSLATABLE: &'static [&'static str] = &["preheader"];

    fn translation_attribute(&self, column: &str) -> Option<&Value> {
        match column {
            "preheader" => self.preheader.as_ref().map(|preheader| &preheader.0),
            _ => None,
        }
    }

    fn translation_attribute_mut(&mut self, column: &str) -> spatie_translatable::Result<&mut Value> {
        match column {
            "preheader" => Ok(&mut self.preheader.get_or_insert_with(|| Json(Value::Object(Map::new()))).0),
            _ => Err(spatie_translatable::Error::UnknownColumn(column.into())),
        }
    }
}

/// The editors compose and send the newsletter; everyone else reads it.
pub struct IssuePolicy;

#[policy]
impl IssuePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        composes(user)
    }

    pub fn update(user: &User, _issue: &Issue) -> Access {
        composes(user)
    }

    pub fn delete(user: &User, _issue: &Issue) -> Access {
        composes(user)
    }

    /// Sends the issue to the user's own address first.
    pub fn send_test(user: &User, _issue: &Issue) -> Access {
        composes(user)
    }

    /// Sends the issue to the subscribers, once.
    pub fn send(user: &User, issue: &Issue) -> Access {
        match issue.status {
            IssueStatus::Sent => Access::deny(Records::IssueSent.message()),
            _ => composes(user),
        }
    }
}

fn composes(user: &User) -> Access {
    if user.role.can_edit() {
        Access::allow()
    } else {
        Access::deny(Records::EditorsWriteNewsletter.message())
    }
}

#[factory(Issue)]
pub struct IssueFactory;

impl IssueFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Issue> {
        create!(Issue {
            publication: Publication::factory(),
            number: fake.unique().number(1..=100_000),
            subject: fake.sentence(),
        })
    }
}
