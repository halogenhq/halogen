use halogen::form::FormValue;
use halogen::i18n::Catalog;
use laravel::auth::{Access, policy};
use laravel::db::{self, Json};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{Meetup, Records, Role, User};

/// What a venue offers the meetups held there, each with the icon of its button in the form.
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
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Amenity {
    #[label(Records::AmenityWifi)]
    #[icon(Wifi)]
    Wifi,
    #[label(Records::AmenityStepFreeAccess)]
    #[icon(PersonWheelchair)]
    StepFreeAccess,
    #[label(Records::AmenityProjector)]
    #[icon(Projector)]
    Projector,
    #[label(Records::AmenityParking)]
    #[icon(Car)]
    Parking,
}

/// Where a venue is on the map, in degrees, as the map picker places it and OpenStreetMap finds it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct Location {
    pub lat: f64,
    pub lng: f64,
}

/// The map picker's `{ "lat": .., "lng": .. }`: a point that lacks either coordinate doesn't decode,
/// so the form refuses it.
impl FormValue for Location {
    type Input = Self;

    fn decode(value: Value) -> Option<Self> {
        // Serde also accepts a positional list, which the picker never sends.
        let Value::Object(_) = value else { return None };
        serde_json::from_value(value).ok()
    }

    fn encode(input: Self) -> Value {
        serde_json::to_value(input).unwrap_or(Value::Null)
    }

    fn from_query(mut value: Value) -> Value {
        for coordinate in ["lat", "lng"] {
            if let Some(degrees) = value.get_mut(coordinate) {
                *degrees = f64::from_query(degrees.take());
            }
        }
        value
    }
}

/// A place where the magazine holds its meetups, in Vietnam or Singapore.
#[model]
pub struct Venue {
    pub id: i64,
    pub name: String,
    /// The street address.
    pub address: String,
    pub city: String,
    /// ISO 3166 alpha-2: `VN`, `SG` or `TH`.
    pub country_code: String,
    pub postal_code: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    /// How many people the room holds.
    pub capacity: i32,
    #[default]
    pub amenities: Json<Vec<Amenity>>,
    /// What organisers need on the night, such as the door code, the Wi-Fi network and a contact, in the
    /// order that they need them.
    #[default]
    pub details: Json<Vec<(String, String)>>,
    /// The paths of the venue's photos on the `public` disk, the first leading.
    #[default]
    pub photos: Json<Vec<String>>,
    /// Where the venue is on the map.
    pub location: Option<Location>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub meetups: HasMany<Meetup>,
}

/// Moderators, editors and admins book venues; everyone reads them, but the door codes and the
/// Wi-Fi stay with the community team who open the venue on the night.
pub struct VenuePolicy;

#[policy]
impl VenuePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _venue: &Venue) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        books(user)
    }

    pub fn update(user: &User, _venue: &Venue) -> Access {
        books(user)
    }

    pub fn delete(user: &User, _venue: &Venue) -> Access {
        books(user)
    }

    /// Reads a venue's details: its door code, its Wi-Fi and who to call on the night.
    pub fn view_details(user: &User) -> bool {
        matches!(user.role, Role::Admin | Role::Moderator)
    }
}

fn books(user: &User) -> Access {
    if user.role.can_moderate() {
        Access::allow()
    } else {
        Access::deny(Records::CommunityBooksVenues.message())
    }
}

#[factory(Venue)]
pub struct VenueFactory;

impl VenueFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Venue> {
        create!(Venue {
            name: fake.company(),
            address: fake.street_address(),
            city: "Hanoi",
            country_code: "VN",
            capacity: fake.number(20..=200),
        })
    }
}
