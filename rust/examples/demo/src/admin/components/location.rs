use halogen::custom::{CustomColumn, CustomEntry};
use halogen::i18n::Label;
use serde::Serialize;

use crate::admin::newsroom::Newsroom;
use crate::models::Location;

/// What the `LocationColumn` and `LocationEntry` components receive besides their own props, which
/// `resources/js/halogen/location.schema.json` describes, with their `Location` under its `$defs`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocationProps {
    /// How close the map that the location links to is.
    pub zoom: u8,
    /// The link to the map, whose `:place` the component fills with the coordinates.
    pub open_map: Label,
    /// In place of the link when there is no location.
    pub no_location: Label,
}

impl LocationProps {
    /// The props of a link to the map at `zoom`, in the reader's words.
    pub fn at(zoom: u8) -> Self {
        Self {
            zoom,
            open_map: Newsroom::OpenMap.into(),
            no_location: Newsroom::NoLocation.into(),
        }
    }
}

/// A venue's coordinates in the table, as a link to the map, with the `LocationColumn` component of
/// the demo's asset module.
pub struct LocationColumn;

impl CustomColumn for LocationColumn {
    const COMPONENT: &'static str = "LocationColumn";
    type Props = LocationProps;
    type Value = Location;
}

/// A venue's place on a static map on its View page, with the `LocationEntry` component of the
/// demo's asset module.
pub struct LocationEntry;

impl CustomEntry for LocationEntry {
    const COMPONENT: &'static str = "LocationEntry";
    type Props = LocationProps;
    type Value = Location;
}
