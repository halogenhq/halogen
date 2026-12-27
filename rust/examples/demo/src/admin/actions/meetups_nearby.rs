use halogen::Icon;
use halogen::action::UrlAction;
use halogen::table::FilterValue;
use halogen::widgets::ListUrl;
use serde_json::json;

use crate::admin::resources::MeetupResource;
use crate::models::Venue;

/// Opens the meetups within 50 km of the venue, other venues' among them, which an organizer checks before booking
/// another night there.
pub fn meetups_nearby() -> UrlAction<Venue> {
    UrlAction::new("Meetups nearby")
        .label("Meetups nearby")
        .icon(Icon::Radar)
        .url_with(|venue: &Venue| {
            let near = json!({ "latitude": venue.latitude?, "longitude": venue.longitude?, "km": 50 });
            let near = FilterValue::from_json(&near)?;
            ListUrl::<MeetupResource>::new().filter_named("near", near).url().ok()
        })
}
