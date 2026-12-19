use halogen::custom::CustomField;
use halogen::i18n::Label;
use serde::Serialize;

use crate::admin::newsroom::Newsroom;
use crate::models::Location;

/// What the `MapPicker` control receives besides its field's props, which
/// `resources/js/halogen/map-picker.schema.json` describes, with its `Location` under its `$defs`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapPickerProps {
    /// The point that the picker starts from, and goes back to, as latitude and longitude.
    pub center: [f64; 2],
    pub zoom: u8,
    /// The map's name for a screen reader.
    pub map: Label,
    /// The latitude's name for a screen reader, and its short name beside its input.
    pub latitude: Label,
    pub lat: Label,
    /// The longitude's name for a screen reader, and its short name beside its input.
    pub longitude: Label,
    pub lng: Label,
    /// The button that goes back to `center`.
    pub use_center: Label,
}

impl MapPickerProps {
    /// A picker that starts from `center` at `zoom`, in the reader's words.
    pub fn at(center: [f64; 2], zoom: u8) -> Self {
        Self {
            center,
            zoom,
            map: Newsroom::PickerMap.into(),
            latitude: Newsroom::PickerLatitude.into(),
            lat: Newsroom::PickerLat.into(),
            longitude: Newsroom::PickerLongitude.into(),
            lng: Newsroom::PickerLng.into(),
            use_center: Newsroom::PickerUseCenter.into(),
        }
    }
}

/// A venue's place on the map, picked with the `MapPicker` control of the demo's asset module
/// (`public/build/halogen-extensions/extensions.js`).
pub struct MapPicker;

impl CustomField for MapPicker {
    const COMPONENT: &'static str = "MapPicker";
    type Props = MapPickerProps;
    type Value = Location;
}
