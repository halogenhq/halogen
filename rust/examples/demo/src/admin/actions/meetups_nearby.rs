use halogen::Icon;
use halogen::action::UrlAction;
use halogen::table::FilterValue;
use halogen::widgets::ListUrl;
use serde_json::json;

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::MeetupResource;
use crate::models::Venue;

/// Opens the meetups within 50 km of the venue, other venues' among them, which an organizer checks before booking
/// another night there.
pub fn meetups_nearby() -> UrlAction<Venue> {
    UrlAction::new("Meetups nearby")
        .label(Newsroom::VenuesMeetupsNearby)
        .icon(Icon::Radar)
        .url_with(|venue: &Venue| {
            let near = FilterValue::from_json(&json!({ "place": venue.location?, "km": 50 }))?;
            ListUrl::<MeetupResource>::new().filter_named("near", near).url().ok()
        })
}
