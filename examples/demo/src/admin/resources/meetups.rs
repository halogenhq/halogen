use halogen::form::{DateTimePicker, Form, Select, TextInput, Toggle};
use halogen::table::{IconColumn, Table, TextColumn};
use halogen::{HasOptions, Icon};

use crate::models::{Meetup, MeetupKind, MeetupPolicy, Venue};

/// The magazine's talks, workshops and socials, at a venue or online.
#[halogen::resource(
    model = Meetup,
    policy = MeetupPolicy,
    navigation_icon = Icon::CalendarDays,
    navigation_group = "Events",
    navigation_sort = 1,
    record_title_attribute = "title"
)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required().max_length(255),
            Select::new(Meetup::kind).enum_options().required(),
            Select::relationship(Meetup::venue_id, Venue::name)
                .label("Venue")
                .preload(),
            DateTimePicker::new(Meetup::starts_at).required(),
            Toggle::new(Meetup::online),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((
            TextColumn::new(Meetup::title).sortable().searchable(),
            TextColumn::new(Meetup::kind).badge().labels(MeetupKind::options()),
            TextColumn::relationship(Meetup::venue, Venue::name).label("Venue"),
            TextColumn::new(Meetup::starts_at).date_time().sortable(),
            IconColumn::new(Meetup::online).boolean(),
        ))
    }
}
