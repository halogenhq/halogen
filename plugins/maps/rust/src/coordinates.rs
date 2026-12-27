use std::sync::Arc;

use halogen::custom::{CustomEntry, CustomLayout, HostEntry};
use halogen::form::{FormComponent, FormValue, HostLayout, TextInput};
use halogen::i18n::Label;
use halogen::table::{Computed, TextColumn};
use halogen::{IntoAbility, ModelColumn, Numeric, TextInputValue};
use serde::{Serialize, Serializer};
use serde_json::Value;

use crate::{ENTRY, Maps, PICKER, Tiles};

type Join<M, V> = Box<dyn FnOnce([TextInput<M, V>; 2]) -> [TextInput<M, V>; 2]>;

/// A place that two columns of numbers hold, for a form, a filter, an entry and a column. `M` is the model, or the
/// input of a filter or an action, and `V` the type of both columns: a float, a `Decimal` or an `Option` of one, which a
/// record without a place needs.
pub struct Coordinates<M, V> {
    latitude: &'static str,
    longitude: &'static str,
    inputs: [TextInput<M, V>; 2],
    join: Join<M, V>,
    label: Label,
    center: Option<Place>,
    zoom: u8,
    required: bool,
}

/// A place in degrees, as an entry's component gets it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
struct Place {
    lat: f64,
    lng: f64,
}

impl<M, V> std::fmt::Debug for Coordinates<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Coordinates")
            .field("latitude", &self.latitude)
            .field("longitude", &self.longitude)
            .finish_non_exhaustive()
    }
}

impl<M: 'static, V: 'static> Coordinates<M, V> {
    /// The place in the columns `latitude` and `longitude`.
    pub fn new<C, D>(latitude: C, longitude: D) -> Self
    where
        C: ModelColumn<M, Value = V> + Copy + 'static,
        D: ModelColumn<M, Value = V> + Copy + 'static,
        V: TextInputValue + FormValue + Numeric,
        V::Number: From<i16>,
    {
        Self {
            latitude: latitude.name(),
            longitude: longitude.name(),
            inputs: [
                TextInput::new(latitude)
                    .label("Latitude")
                    .min_value((-90_i16).into())
                    .max_value(90_i16.into()),
                TextInput::new(longitude)
                    .label("Longitude")
                    .min_value((-180_i16).into())
                    .max_value(180_i16.into()),
            ],
            join: Box::new(move |[lat, lng]| [lat.required_with(longitude), lng.required_with(latitude)]),
            label: "Location".into(),
            center: None,
            zoom: 13,
            required: false,
        }
    }

    /// Names the place, "Location" by default.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = label.into();
        self
    }

    /// Sets where the picker's map starts while there is no place, the world by default.
    ///
    /// # Panics
    ///
    /// When it is no place: a latitude is within 90 degrees and a longitude within 180.
    #[track_caller]
    pub fn center(mut self, latitude: f64, longitude: f64) -> Self {
        let center = Place::new(latitude, longitude);
        assert!(
            center.is_some(),
            "`center({latitude}, {longitude})` is no place: a latitude is within 90 degrees and a longitude within 180"
        );
        self.center = center;
        self
    }

    /// Sets how near the maps start, from 0, the world, to 19, a building. It is 13 by default, a district.
    ///
    /// # Panics
    ///
    /// When `zoom` is more than 19.
    #[track_caller]
    pub fn zoom(mut self, zoom: u8) -> Self {
        assert!(zoom <= 19, "`zoom({zoom})` isn't between 0 and 19");
        self.zoom = zoom;
        self
    }

    /// Makes the form need a place.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Shows the place in the form and lets nobody change it there.
    pub fn disabled(mut self) -> Self {
        self.inputs = self.inputs.map(TextInput::disabled);
        self
    }

    /// Lets only the users that `ability` allows change the place in the form. Any other user sees it.
    pub fn editable_for<U, Mk>(mut self, ability: impl IntoAbility<U, (), Mk>) -> Self
    where
        U: Send + Sync + 'static,
    {
        self.inputs = self.inputs.map(|input| input.editable_for(ability));
        self
    }

    /// A map around the inputs of the two columns. A click on it fills them.
    pub fn picker(self) -> HostLayout<dyn FormComponent<M>> {
        let props = PickerProps {
            label: self.label,
            latitude: self.latitude,
            longitude: self.longitude,
            map: MapProps {
                tiles: PanelTiles,
                center: self.center,
                zoom: self.zoom,
                labels: MapLabels {
                    failed: "The map can't load. Type the coordinates instead.".into(),
                    pick: Some("Map: click to place the pin".into()),
                    keys: Some(
                        "The arrow keys move the map, plus and minus zoom it, and Enter places the pin in the middle."
                            .into(),
                    ),
                    ..MapLabels::default()
                },
            },
        };
        let inputs = if self.required {
            self.inputs.map(TextInput::required)
        } else {
            (self.join)(self.inputs).map(TextInput::without_required_mark)
        };
        MapsPicker::new(props).schema(inputs)
    }

    /// A map of the record's place, over a link that opens it.
    pub fn entry(self, name: &'static str) -> HostEntry<M>
    where
        M: Serialize,
    {
        let props = EntryProps {
            link: PanelLink,
            none: "No location".into(),
            map: MapProps {
                tiles: PanelTiles,
                center: self.center,
                zoom: self.zoom,
                labels: MapLabels {
                    failed: "The map can't load.".into(),
                    ..MapLabels::default()
                },
            },
        };
        let (latitude, longitude) = (self.latitude, self.longitude);
        MapsEntry::computed(name, props, move |record: &M| Place::of(record, latitude, longitude)).label(self.label)
    }

    /// The record's coordinates, with a link that opens the place.
    pub fn column(self, name: &'static str) -> TextColumn<M, Option<String>, Computed>
    where
        M: Serialize,
    {
        let (latitude, longitude) = (self.latitude, self.longitude);
        let place = move |record: &M| Place::of(record, latitude, longitude);
        TextColumn::computed(name, move |record| {
            place(record).map(|place| place.fill("{lat}, {lng}"))
        })
        .label(self.label)
        .placeholder("No location")
        .url_with(move |record| place(record).map(|place| place.fill(&settings().link)))
        .open_url_in_new_tab()
    }
}

impl Place {
    fn new(lat: f64, lng: f64) -> Option<Self> {
        (lat.abs() <= 90.0 && lng.abs() <= 180.0).then_some(Self { lat, lng })
    }

    // The columns as the model serializes them, as an entry of either reads it.
    fn of<M: Serialize>(record: &M, latitude: &str, longitude: &str) -> Option<Self> {
        let record = serde_json::to_value(record).ok()?;
        let degrees = |column: &str| match record.get(column)? {
            Value::Number(number) => number.as_f64(),
            Value::String(text) => text.parse().ok(),
            _ => None,
        };
        Self::new(degrees(latitude)?, degrees(longitude)?)
    }

    fn fill(self, template: &str) -> String {
        template
            .replace("{lat}", &decimal(self.lat))
            .replace("{lng}", &decimal(self.lng))
    }
}

fn decimal(degrees: f64) -> String {
    let text = format!("{degrees:.7}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

struct MapsPicker;

impl CustomLayout for MapsPicker {
    const COMPONENT: &'static str = PICKER;
    type Props = PickerProps;
}

struct MapsEntry;

impl CustomEntry for MapsEntry {
    const COMPONENT: &'static str = ENTRY;
    type Props = EntryProps;
    type Value = Place;
}

#[derive(Serialize)]
struct PickerProps {
    label: Label,
    latitude: &'static str,
    longitude: &'static str,
    map: MapProps,
}

#[derive(Serialize)]
struct EntryProps {
    link: PanelLink,
    none: Label,
    map: MapProps,
}

#[derive(Serialize)]
struct MapProps {
    tiles: PanelTiles,
    center: Option<Place>,
    zoom: u8,
    labels: MapLabels,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MapLabels {
    map: Label,
    zoom_in: Label,
    zoom_out: Label,
    failed: Label,
    #[serde(skip_serializing_if = "Option::is_none")]
    pick: Option<Label>,
    #[serde(skip_serializing_if = "Option::is_none")]
    keys: Option<Label>,
}

impl Default for MapLabels {
    fn default() -> Self {
        Self {
            map: "Map".into(),
            zoom_in: "Zoom in".into(),
            zoom_out: "Zoom out".into(),
            failed: Label::default(),
            pick: None,
            keys: None,
        }
    }
}

// What the request's panel set on the plugin, which the props read as they serialize.
fn settings() -> Arc<Maps> {
    halogen::plugin_now::<Maps>().unwrap_or_default()
}

struct PanelTiles;

impl Serialize for PanelTiles {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Tiles::serialize(&settings().tiles, serializer)
    }
}

struct PanelLink;

impl Serialize for PanelLink {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&settings().link)
    }
}
