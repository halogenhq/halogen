use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, civil};

use crate::models::{Meetup, User};

/// A slot of a meetup's programme, which the meetup form writes in order.
#[model]
pub struct AgendaItem {
    pub id: i64,
    pub meetup_id: i64,
    pub title: String,
    /// When the slot starts, on the meetup's day.
    pub starts_at: civil::Time,
    /// How long the slot takes.
    pub minutes: Option<i32>,
    /// The slot's place in the programme, from 1.
    #[default]
    pub position: i32,
    /// Agreed with its speaker, so it can be rescheduled but not removed.
    #[default]
    pub confirmed: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub meetup: BelongsTo<Meetup>,
}

halogen::columns!(AgendaItem);

/// The programme is the editors': moderators edit a meetup's logistics but not its agenda. A
/// confirmed slot can't be removed, only rescheduled.
pub struct AgendaItemPolicy;

#[policy]
impl AgendaItemPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        programmes(user)
    }

    pub fn update(user: &User, _item: &AgendaItem) -> Access {
        programmes(user)
    }

    pub fn delete(user: &User, item: &AgendaItem) -> Access {
        match item.confirmed {
            true => Access::deny("A confirmed slot can't be removed, only rescheduled."),
            false => programmes(user),
        }
    }
}

fn programmes(user: &User) -> Access {
    match user.role.can_edit() {
        true => Access::allow(),
        false => Access::deny("The editors set the programme."),
    }
}

#[factory(AgendaItem)]
pub struct AgendaItemFactory;

impl AgendaItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AgendaItem> {
        create!(AgendaItem {
            meetup: Meetup::factory(),
            title: fake.sentence(),
            starts_at: civil::time(18, 30, 0, 0),
            minutes: 20,
        })
    }
}
