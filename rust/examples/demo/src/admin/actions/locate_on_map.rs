use halogen::action::FormAction;
use halogen::form::FormState;
use halogen::{Action, ActionDefinition, ActionResult, Notification, Status};
use laravel::auth::Access;
use laravel::http::client;
use laravel::lang;
use laravel::rate_limit::Limit;
use serde::{Deserialize, Serialize};

use crate::models::{User, Venue, VenuePolicy};

/// OpenStreetMap's geocoder, whose usage policy asks each app to name itself and to send one search a
/// second at most: <https://operations.osmfoundation.org/policies/nominatim/>.
pub const NOMINATIM: &str = "https://nominatim.openstreetmap.org/search";

/// A structured search of the geocoder, for its best match in one of the given countries.
#[derive(Serialize)]
struct Search {
    street: String,
    city: String,
    postalcode: Option<String>,
    countrycodes: Option<String>,
    format: &'static str,
    limit: u8,
}

/// A place that the geocoder found, whose coordinates it writes as text.
#[derive(Deserialize)]
struct Place {
    lat: String,
    lon: String,
}

/// Puts a venue's pin where its address is, as OpenStreetMap finds it, so that organisers don't hunt
/// for the place on the map. The form shows the pin at once, and the save writes it.
#[derive(Action)]
pub struct LocateOnMap;

impl FormAction<Venue> for LocateOnMap {
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Locate on map").rate_limit(Limit::per_minute(10))
    }

    async fn authorize(user: &User, venue: Option<&Venue>) -> laravel::Result<Access> {
        Ok(match venue {
            Some(venue) => VenuePolicy::update(user, venue),
            None => VenuePolicy::create(user),
        })
    }

    async fn handle(state: &mut FormState<Venue>, _user: &User, _: ()) -> laravel::Result<ActionResult> {
        let (Some(street), Some(city)) = (
            state.get(Venue::address).filter(|street| !street.trim().is_empty()),
            state.get(Venue::city).filter(|city| !city.trim().is_empty()),
        ) else {
            return Err(laravel::abort_with(
                422,
                lang::get!("Enter the address and the city first"),
            ));
        };
        let app = &laravel::config().app;
        let places: Vec<Place> = client::get(NOMINATIM)
            .header("user-agent", format!("{} ({})", app.name, app.url))
            .accept_json()
            .query(Search {
                street,
                city,
                postalcode: state.get(Venue::postal_code).flatten(),
                countrycodes: state.get(Venue::country_code).map(|code| code.to_lowercase()),
                format: "jsonv2",
                limit: 1,
            })
            .ensure_successful()
            .await
            .map_err(|_| {
                laravel::abort_with(
                    503,
                    lang::get!("OpenStreetMap can't be reached. Try again in a moment."),
                )
            })?
            .json()
            .map_err(|_| laravel::abort_with(502, lang::get!("Couldn't find the address. Place the pin by hand.")))?;
        let Some((lat, lng)) = places
            .first()
            .and_then(|place| Some((place.lat.parse::<f64>().ok()?, place.lon.parse::<f64>().ok()?)))
        else {
            return Ok(ActionResult::notify(
                Notification::new("OpenStreetMap doesn't know this address. Place the pin by hand.")
                    .status(Status::Warning),
            ));
        };
        state.set(Venue::latitude, Some(lat));
        state.set(Venue::longitude, Some(lng));
        Ok(ActionResult::none())
    }
}
