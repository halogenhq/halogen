use std::collections::BTreeMap;

use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::model;
use laravel::time::{Timestamp, civil};

use crate::models::User;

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
    pub audiences: Json<Vec<String>>,
    pub starts_at: civil::Time,
    pub ends_at: Option<civil::Time>,
    #[default]
    pub online: bool,
    /// Where an online meetup streams, which only an online meetup's form shows and requires.
    pub stream_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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
