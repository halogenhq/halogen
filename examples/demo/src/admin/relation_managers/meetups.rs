use halogen::form::{DateTimePicker, Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{HasOptions, Icon};

use crate::models::{Meetup, MeetupKind, Venue};

/// The meetups held at a venue, which is what a venue's page is about.
#[halogen::relation_manager(relationship = Venue::meetups, record_title_attribute = "title", icon = Icon::CalendarDays)]
impl MeetupsRelationManager {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required().max_length(255),
            DateTimePicker::new(Meetup::starts_at).required(),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((
            TextColumn::new(Meetup::title).searchable(),
            TextColumn::new(Meetup::kind).badge().labels(MeetupKind::options()),
            TextColumn::new(Meetup::starts_at).date_time().sortable(),
        ))
    }
}
