use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Meetup, User};

/// A slot of a meetup's agenda, which the meetup form's has-many repeater writes, in order.
#[model]
pub struct AgendaItem {
    pub id: i64,
    pub meetup_id: i64,
    pub title: String,
    /// How long the slot takes, in minutes.
    pub minutes: Option<i32>,
    /// The slot's place in the agenda, from 1.
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub meetup: BelongsTo<Meetup>,
}

halogen::columns!(AgendaItem);

/// `@readonly.test` users may edit a meetup but neither add nor change its agenda's slots, and
/// `@contributor.test` users may add and change them but not remove one.
pub struct AgendaItemPolicy;

#[policy]
impl AgendaItemPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> bool {
        !user.email.ends_with("@readonly.test")
    }

    pub fn update(user: &User, _item: &AgendaItem) -> Access {
        if user.email.ends_with("@readonly.test") {
            Access::deny("You can't change the agenda.")
        } else {
            Access::allow()
        }
    }

    pub fn delete(user: &User, _item: &AgendaItem) -> Access {
        if user.is_contributor() {
            Access::deny("You can't remove a slot from the agenda.")
        } else {
            Access::allow()
        }
    }
}
