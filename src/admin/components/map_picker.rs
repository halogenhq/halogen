use halogen::custom::CustomField;
use serde::Serialize;

/// What the `MapPicker` control receives besides its field's props, which `cargo test` exports to
/// `resources/js/halogen/map-picker.gen.ts`.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/map-picker.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct MapPickerProps {
    /// The point that the picker starts from, and goes back to, as latitude and longitude.
    pub center: [f64; 2],
    pub zoom: u8,
}

/// A venue's place on the map, as `{ "lat": .., "lng": .. }`, picked with the `MapPicker` control of the
/// demo's asset module (`public/build/halogen-extensions.js`).
pub struct MapPicker;

impl CustomField for MapPicker {
    const COMPONENT: &'static str = "MapPicker";
    type Props = MapPickerProps;
}
