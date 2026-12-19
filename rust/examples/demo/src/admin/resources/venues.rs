use halogen::action::{self, EditAction};
use halogen::custom::{CustomColumn, CustomEntry, CustomField};
use halogen::entries::{ImageEntry, Infolist, KeyValueEntry, RepeatableEntry, TextEntry};
use halogen::form::{
    Autocapitalize, Autocomplete, Fieldset, FileUpload, FileVisibility, Form, FormActions, FusedGroup, KeyValue,
    PanelLayout, TextInput, ToggleButtons,
};
use halogen::relation_manager::{RelationManager, RelationManagers};
use halogen::schema::Alignment;
use halogen::table::{
    CollapsiblePanel, ContainerSize, FontWeight, ImageColumn, Responsive, Split, Stack, Table, TextColumn,
};
use halogen::widgets::{WidgetPage, Widgets};
use halogen::{HasIcon, HasOptions, Icon, ability};

use crate::admin::actions::{LocateOnMap, ScheduleMeetup, meetups_nearby};
use crate::admin::components::{LocationColumn, LocationEntry, LocationProps, MapPicker, MapPickerProps};
use crate::admin::navigation::Desk;
use crate::admin::newsroom::Newsroom;
use crate::admin::relation_managers::MeetupsRelationManager;
use crate::admin::widgets::VenueActivity;
use crate::models::{Amenity, Meetup, User, Venue, VenuePolicy};

/// The places where the magazine holds its meetups, whose View page tells organisers the logistics
/// of the night.
#[halogen::resource(
    model = Venue,
    policy = VenuePolicy,
    model_label = Newsroom::VenuesModel,
    plural_model_label = Newsroom::VenuesPlural,
    navigation_label = Newsroom::VenuesNavigation,
    without_tenant_scope,
    navigation_icon = Icon::MapPin,
    navigation_group = Desk::Events,
    navigation_sort = 2,
    record_title_attribute = Venue::name,
    globally_searchable_attributes = [Venue::name, Venue::city]
)]
impl halogen::ResourceHooks for VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.columns(2).components((
            TextInput::new(Venue::name)
                .label(Newsroom::VenuesName)
                .required()
                .max_length(255),
            TextInput::new(Venue::capacity)
                .label(Newsroom::VenuesCapacity)
                .required()
                .min_value(1)
                .suffix(Newsroom::VenuesSeats),
            // A heading over the address rather than a second box in the form's card.
            Fieldset::new(Newsroom::VenuesAddress)
                .without_border()
                .columns(2)
                .column_span_full()
                .schema((
                    TextInput::new(Venue::address)
                        .label(Newsroom::VenuesStreet)
                        .required()
                        .max_length(255)
                        .column_span_full(),
                    // Read together on an envelope, so they share one control: the postcode, then the city.
                    FusedGroup::new(Newsroom::VenuesPostalCodeAndCity).columns(3).schema((
                        // Vietnamese and Singaporean postcodes are six digits, and Thai ones five. The token lets
                        // the browser's contact AutoFill fill the postcode itself.
                        TextInput::new(Venue::postal_code)
                            .label(Newsroom::VenuesPostalCode)
                            .integer()
                            .min_length(5)
                            .max_length(6)
                            .autocomplete(Autocomplete::PostalCode),
                        // The cities that already host meetups come first, written as the website writes them.
                        TextInput::new(Venue::city)
                            .label(Newsroom::VenuesCity)
                            .required()
                            .max_length(100)
                            .datalist(["Hà Nội", "Hồ Chí Minh City", "Đà Nẵng", "Singapore", "Bangkok"])
                            .autocapitalize(Autocapitalize::Words)
                            .autocomplete(Autocomplete::AddressLevel2)
                            .column_span(2),
                    )),
                    // The Forge runs meetups in three countries.
                    TextInput::new(Venue::country_code)
                        .label(Newsroom::VenuesCountry)
                        .required()
                        .alpha()
                        .length(2)
                        .one_of(["VN", "SG", "TH"])
                        .helper_text(Newsroom::VenuesCountryHelp),
                    // Fills the map's pin below from the address, which organisers then adjust by hand.
                    FormActions::new().add::<LocateOnMap>(),
                )),
            // Organisers paste the venue's number into their phones on the night.
            TextInput::new(Venue::phone)
                .label(Newsroom::VenuesPhone)
                .tel()
                .max_length(30)
                .copyable(),
            TextInput::new(Venue::website)
                .label(Newsroom::VenuesWebsite)
                .url()
                .prefix_icon(Icon::Globe)
                .max_length(255),
            // The organisers know the amenities by their icons, and each one names itself on hover.
            ToggleButtons::new(Venue::amenities)
                .label(Newsroom::VenuesAmenities)
                .options(Amenity::options())
                .icons(Amenity::icons())
                .tooltips(Amenity::options())
                .hidden_button_labels()
                .multiple()
                .column_span_full(),
            // The door code and the Wi-Fi are the community team's, who open the venue on the night.
            KeyValue::new(Venue::details)
                .label(Newsroom::VenuesDetails)
                .visible_for(ability!(VenuePolicy::view_details))
                .key_label(Newsroom::VenuesDetail)
                .value_label(Newsroom::VenuesValue)
                .key_placeholder(Newsroom::VenuesDoorCode)
                .value_placeholder("2468#")
                .helper_text(Newsroom::VenuesDetailsHelp)
                .column_span_full(),
            // The first photo leads on the website, whose gallery shows ten at most.
            FileUpload::new(Venue::photos)
                .label(Newsroom::VenuesPhotos)
                .image()
                .disk("public")
                .directory("venues")
                .reorderable()
                .max_files(10)
                .panel_layout(PanelLayout::Grid)
                .append_files()
                .column_span_full(),
            MapPicker::new(
                Venue::location,
                MapPickerProps {
                    center: [21.0285, 105.8542],
                    zoom: 12,
                },
            )
            .label(Newsroom::VenuesLocation)
            .column_span_full(),
        ))
    }

    fn infolist(infolist: Infolist<Venue>) -> Infolist<Venue> {
        // The address beside the capacity, and the city beside the phone: an entry spans both columns
        // unless it takes one.
        infolist.columns(2).components((
            TextEntry::new(Venue::address)
                .label(Newsroom::VenuesAddress)
                .inline_label()
                .icon(Icon::MapPin)
                .column_span(1),
            TextEntry::new(Venue::capacity)
                .label(Newsroom::VenuesCapacity)
                .inline_label()
                .numeric(0)
                .suffix(Newsroom::VenuesSeatsSuffix)
                .alignment(Alignment::End)
                .column_span(1),
            TextEntry::new(Venue::city).label(Newsroom::VenuesCity).column_span(1),
            TextEntry::new(Venue::phone)
                .label(Newsroom::VenuesPhone)
                .placeholder(Newsroom::VenuesNoPhone)
                .column_span(1),
            ImageEntry::new(Venue::photos)
                .label(Newsroom::VenuesPhotos)
                .alt(Newsroom::VenuesPhoto)
                .disk("public")
                .stacked()
                .limit(4)
                .size(96)
                .placeholder(Newsroom::VenuesNoPhotos)
                .column_span_full(),
            KeyValueEntry::new(Venue::details)
                .label(Newsroom::VenuesDetails)
                .visible_for(ability!(VenuePolicy::view_details))
                .key_label(Newsroom::VenuesDetail)
                .value_label(Newsroom::VenuesValue)
                .column_span_full(),
            LocationEntry::new(Venue::location, LocationProps::at(16))
                .label(Newsroom::VenuesLocation)
                .column_span_full(),
            TextEntry::count(Venue::meetups)
                .label(Newsroom::VenuesMeetupsBooked)
                .numeric(0)
                .column_span(1),
            RepeatableEntry::relationship(Venue::meetups)
                .label(Newsroom::VenuesMeetups)
                .placeholder(Newsroom::VenuesNoMeetups)
                .grid(2)
                .schema((
                    TextEntry::new(Meetup::title).hidden_label(),
                    TextEntry::new(Meetup::starts_at)
                        .label(Newsroom::VenuesStarts)
                        .date_time(),
                    TextEntry::new(Meetup::ends_at)
                        .label(Newsroom::VenuesEnds)
                        .time()
                        .placeholder(Newsroom::VenuesOpenEnd),
                    TextEntry::new(Meetup::price)
                        .label(Newsroom::VenuesEntry)
                        .money("VND")
                        .placeholder(Newsroom::VenuesFree),
                ))
                .column_span_full(),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table
            .columns_layout((
                ImageColumn::new(Venue::photos)
                    .label(Newsroom::VenuesPhotos)
                    .decorative()
                    .disk("public")
                    .visibility(FileVisibility::Public)
                    .stacked()
                    .limit(3),
                Split::new((
                    Stack::new((
                        TextColumn::new(Venue::name)
                            .label(Newsroom::VenuesName)
                            .weight(FontWeight::SemiBold)
                            .sortable()
                            .searchable(),
                        TextColumn::new(Venue::city)
                            .label(Newsroom::VenuesCity)
                            .sortable()
                            .searchable(),
                    )),
                    TextColumn::new(Venue::capacity)
                        .label(Newsroom::VenuesCapacity)
                        .numeric(0)
                        .suffix(Newsroom::VenuesSeatsSuffix)
                        .sortable(),
                ))
                .from(ContainerSize::Xs),
                CollapsiblePanel::new((
                    LocationColumn::new(Venue::location, LocationProps::at(15)).label(Newsroom::VenuesLocation),
                ))
                .collapsed(),
            ))
            .content_grid(
                Responsive::new(1)
                    .from(ContainerSize::Xl3, 2)
                    .from(ContainerSize::Xl5, 3),
            )
            // The meetups' venues stay a few dozen, which an organiser sorts and searches in the
            // browser while planning.
            .client_side()
    }

    /// An organiser reading about a venue plans the next night there, once nothing else is on around it.
    fn view_header_actions(actions: action::Actions<Self>) -> action::Actions<Self> {
        actions
            .add::<ScheduleMeetup>()
            .add_url(meetups_nearby())
            .add::<EditAction>()
    }

    /// An organiser reading about a venue sees what it has hosted, under the venue's View page.
    fn footer_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<VenueActivity>(|widget| widget.on(WidgetPage::View))
    }

    /// A venue's page is about its meetups, so their table comes with the page.
    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add_with::<MeetupsRelationManager>(RelationManager::eager)
    }
}

/// The form that books a venue from a meetup's venue select: what the night needs, its name, seats
/// and address. Its photos, amenities and door code wait for the venue's own page.
pub(super) fn booking_form(form: Form<Venue>) -> Form<Venue> {
    form.columns(2).components((
        TextInput::new(Venue::name)
            .label(Newsroom::VenuesName)
            .required()
            .max_length(255),
        TextInput::new(Venue::capacity)
            .label(Newsroom::VenuesCapacity)
            .required()
            .min_value(1)
            .suffix(Newsroom::VenuesSeats),
        TextInput::new(Venue::address)
            .label(Newsroom::VenuesAddress)
            .required()
            .max_length(255)
            .column_span_full(),
        TextInput::new(Venue::city)
            .label(Newsroom::VenuesCity)
            .required()
            .max_length(100),
        TextInput::new(Venue::country_code)
            .label(Newsroom::VenuesCountry)
            .required()
            .alpha()
            .length(2)
            .one_of(["VN", "SG", "TH"]),
    ))
}
