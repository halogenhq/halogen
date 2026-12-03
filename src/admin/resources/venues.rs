use halogen::Icon;
use halogen::custom::{CustomColumn, CustomField};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::widgets::Widgets;

use crate::admin::components::{LocationColumn, LocationProps, MapPicker, MapPickerProps};
use crate::admin::relation_managers::MeetupsRelationManager;
use crate::admin::widgets::VenueActivity;
use crate::models::{User, Venue, VenuePolicy};

/// The places where the magazine holds its meetups.
#[halogen::resource(
    model = Venue,
    policy = VenuePolicy,
    view = true,
    navigation_icon = Icon::MapPin,
    navigation_group = "Events",
    navigation_sort = 2,
    record_title_attribute = "name"
)]
impl VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.columns(2).components((
            TextInput::new(Venue::name).required().max_length(255),
            TextInput::new(Venue::address).required().max_length(255),
            TextInput::new(Venue::city).required().max_length(100),
            TextInput::new(Venue::country_code)
                .label("Country")
                .required()
                .alpha()
                .length(2),
            TextInput::new(Venue::capacity).required().min_value(1),
            MapPicker::new(
                Venue::location,
                MapPickerProps {
                    center: [21.0285, 105.8542],
                    zoom: 12,
                },
            )
            .label("Location")
            .column_span_full(),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((
            TextColumn::new(Venue::name).sortable().searchable(),
            TextColumn::new(Venue::city).sortable().searchable(),
            TextColumn::new(Venue::capacity).numeric(0).sortable(),
            LocationColumn::new(Venue::location, LocationProps { zoom: 15 }).label("Location"),
        ))
    }

    fn footer_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<VenueActivity>()
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<MeetupsRelationManager>()
    }
}
