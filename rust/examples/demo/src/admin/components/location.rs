use halogen::custom::{CustomColumn, CustomEntry};
use serde::Serialize;

/// What the `LocationColumn` and `LocationEntry` components receive besides their own props, which
/// `cargo test` exports to `resources/js/halogen/location.gen.ts`.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/location.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct LocationProps {
    /// How close the map that the location links to is.
    pub zoom: u8,
}

/// A venue's coordinates in the table, as a link to the map, with the `LocationColumn` component of
/// the demo's asset module.
pub struct LocationColumn;

impl CustomColumn for LocationColumn {
    const COMPONENT: &'static str = "LocationColumn";
    type Props = LocationProps;
}

/// A venue's place on a static map on its View page, with the `LocationEntry` component of the
/// demo's asset module.
pub struct LocationEntry;

impl CustomEntry for LocationEntry {
    const COMPONENT: &'static str = "LocationEntry";
    type Props = LocationProps;
}
