use halogen::action::{self, EditAction};
use halogen::custom::{CustomColumn, CustomEntry, CustomField};
use halogen::entries::{ImageEntry, Infolist, KeyValueEntry, RepeatableEntry, SparklineEntry, TextEntry};
use halogen::form::{
    Autocapitalize, Autocomplete, Fieldset, FileUpload, FileVisibility, Form, FormActions, FusedGroup, KeyValue,
    PanelLayout, PhoneFormat, PhoneInput, Select, TextInput, ToggleButtons,
};
use halogen::relation_manager::{RelationManager, RelationManagers};
use halogen::schema::Alignment;
use halogen::table::{
    CollapsiblePanel, ContainerSize, FontWeight, ImageColumn, Responsive, Split, Stack, Sum, Table, TextColumn,
};
use halogen::widgets::{Interval, WidgetPage, Widgets};
use halogen::{HasIcon, HasOptions, Icon, ability};

use crate::admin::actions::{LocateOnMap, ScheduleMeetup, meetups_nearby};
use crate::admin::components::{LocationColumn, LocationEntry, LocationProps, MapPicker, MapPickerProps};
use crate::admin::navigation::Desk;
use crate::admin::relation_managers::MeetupsRelationManager;
use crate::admin::widgets::VenueActivity;
use crate::models::{Amenity, Meetup, User, Venue, VenuePolicy};

/// The countries where the magazine runs its meetups.
const COUNTRIES: [&str; 3] = ["VN", "SG", "TH"];

/// The places where the magazine holds its meetups, whose View page tells organisers the logistics
/// of the night.
#[halogen::resource(
    model = Venue,
    policy = VenuePolicy,
    model_label = "venue",
    plural_model_label = "venues",
    navigation_label = "Venues",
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
            TextInput::new(Venue::name).required().max_length(255).column_span(1),
            TextInput::new(Venue::capacity)
                .required()
                .min_value(1)
                .suffix("seats")
                .column_span(1),
            // A heading over the address rather than a second box in the form's card.
            Fieldset::new("Address")
                .without_border()
                .columns(2)
                .column_span_full()
                .schema((
                    TextInput::new(Venue::address)
                        .label("Street")
                        .required()
                        .max_length(255)
                        .column_span_full(),
                    // Read together on an envelope, so they share one control: the postcode, then the city.
                    FusedGroup::new("Postal code and city").columns(3).schema((
                        // Vietnamese and Singaporean postcodes are six digits, and Thai ones five. The token lets
                        // the browser's contact AutoFill fill the postcode itself.
                        TextInput::new(Venue::postal_code)
                            .integer()
                            .min_length(5)
                            .max_length(6)
                            .autocomplete(Autocomplete::PostalCode),
                        // The cities that already host meetups come first, written as the website writes them.
                        TextInput::new(Venue::city)
                            .required()
                            .max_length(100)
                            .datalist(["Hà Nội", "Hồ Chí Minh City", "Đà Nẵng", "Singapore", "Bangkok"])
                            .autocapitalize(Autocapitalize::Words)
                            .autocomplete(Autocomplete::AddressLevel2)
                            .column_span(2),
                    )),
                    Select::country(Venue::country_code)
                        .label("Country")
                        .only(COUNTRIES)
                        .required(),
                    // Fills the map's pin below from the address, which organisers then adjust by hand.
                    FormActions::new().add::<LocateOnMap>(),
                )),
            // The venue's own number, which the browser would fill with the organiser's.
            PhoneInput::new(Venue::phone)
                .default_country("VN")
                .only(COUNTRIES)
                .autocomplete(Autocomplete::Off)
                .column_span(1),
            TextInput::new(Venue::website)
                .url()
                .prefix_icon(Icon::Globe)
                .max_length(255)
                .column_span(1),
            // The organisers know the amenities by their icons, and each one names itself on hover.
            ToggleButtons::new(Venue::amenities)
                .options(Amenity::options())
                .icons(Amenity::icons())
                .tooltips(Amenity::options())
                .hidden_button_labels()
                .multiple()
                .column_span_full(),
            // The door code and the Wi-Fi are the community team's, who open the venue on the night and read the
            // details in the order that they set, the door code first.
            KeyValue::new(Venue::details)
                .visible_for(ability!(VenuePolicy::view_details))
                .key_label("Detail")
                .value_label("Value")
                .key_placeholder("Door code")
                .value_placeholder("2468#")
                .helper_text(
                    "What organisers need on the night, in the order that they need it: the door code, the \
                     Wi-Fi, a contact.",
                )
                .column_span_full(),
            // The first photo leads on the website, whose gallery shows ten at most.
            FileUpload::new(Venue::photos)
                .image()
                .disk("public")
                .directory("venues")
                .reorderable()
                .max_files(10)
                .panel_layout(PanelLayout::Grid)
                .append_files()
                .column_span_full(),
            MapPicker::new(Venue::location, MapPickerProps::at([21.0285, 105.8542], 12)).column_span_full(),
        ))
    }

    fn infolist(infolist: Infolist<Venue>) -> Infolist<Venue> {
        // The address beside the capacity, and the city beside its country: an entry spans both columns
        // unless it takes one.
        infolist.columns(2).components((
            TextEntry::new(Venue::address).inline_label().icon(Icon::MapPin),
            TextEntry::new(Venue::capacity)
                .inline_label()
                .numeric(0)
                .suffix(" seats")
                .alignment(Alignment::End),
            TextEntry::new(Venue::city),
            TextEntry::new(Venue::country_code).label("Country").country_name(),
            // Organisers call the venue from their phones on the night, or paste its number into a message.
            TextEntry::new(Venue::phone)
                .phone(PhoneFormat::International)
                .copyable()
                .placeholder("No phone"),
            ImageEntry::new(Venue::photos)
                .alt("Photo of the venue")
                .disk("public")
                .openable()
                .stacked()
                .limit(4)
                .size(96)
                .placeholder("No photos")
                .column_span_full(),
            KeyValueEntry::new(Venue::details)
                .visible_for(ability!(VenuePolicy::view_details))
                .key_label("Detail")
                .value_label("Value")
                .column_span_full(),
            LocationEntry::new(Venue::location, LocationProps::at(16)).column_span_full(),
            TextEntry::count(Venue::meetups).label("Meetups booked").numeric(0),
            // The months when it is busy, which an organizer plans around.
            SparklineEntry::trend(Venue::meetups, Meetup::starts_at)
                .per(Interval::Month)
                .last(12)
                .label("Meetups per month"),
            RepeatableEntry::relationship(Venue::meetups)
                .label("Meetups")
                .placeholder("No meetups yet")
                .grid(2)
                .schema((
                    TextEntry::new(Meetup::title).hidden_label(),
                    TextEntry::new(Meetup::starts_at).label("Starts").date_time(),
                    TextEntry::new(Meetup::ends_at)
                        .label("Ends")
                        .time()
                        .placeholder("Open end"),
                    TextEntry::new(Meetup::price)
                        .label("Entry")
                        .money("VND")
                        .placeholder("Free"),
                ))
                .column_span_full(),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table
            .columns_layout((
                // An organiser looks around the rooms of several venues without leaving the list.
                ImageColumn::new(Venue::photos)
                    .alt("Photo of the venue")
                    .openable()
                    .disk("public")
                    .visibility(FileVisibility::Public)
                    .stacked()
                    .limit(3),
                Split::new((
                    Stack::new((
                        TextColumn::new(Venue::name)
                            .weight(FontWeight::SemiBold)
                            .sortable()
                            .searchable(),
                        TextColumn::new(Venue::city).sortable().searchable(),
                    )),
                    // An organiser who searches a city reads how many seats its venues hold together.
                    TextColumn::new(Venue::capacity)
                        .numeric(0)
                        .suffix(" seats")
                        .sortable()
                        .summarize(Sum::new()),
                ))
                .from(ContainerSize::Xs),
                CollapsiblePanel::new((LocationColumn::new(Venue::location, LocationProps::at(15)),)).collapsed(),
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
        TextInput::new(Venue::name).required().max_length(255).column_span(1),
        TextInput::new(Venue::capacity)
            .required()
            .min_value(1)
            .suffix("seats")
            .column_span(1),
        TextInput::new(Venue::address)
            .required()
            .max_length(255)
            .column_span_full(),
        TextInput::new(Venue::city).required().max_length(100).column_span(1),
        Select::country(Venue::country_code)
            .label("Country")
            .only(COUNTRIES)
            .required()
            .column_span(1),
    ))
}
