use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::form::{DateTimePicker, Form, Select, TextInput};
use halogen::table::{IconColumn, SortDirection, Table, TextColumn};
use halogen::{Color, Icon};

use crate::admin::actions::CancelMeetup;
use crate::admin::newsroom::Newsroom;
use crate::models::{Meetup, MeetupKind, Venue};

/// The meetups held at a venue, which is what a venue's page is about. Its View page shows them
/// read-only; its edit page books another meetup there, and calls one off when the venue falls
/// through.
#[halogen::relation_manager(relationship = Venue::meetups, record_title_attribute = Meetup::title, icon = Icon::CalendarDays)]
impl halogen::RelationManagerHooks for MeetupsRelationManager {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title)
                .label(Newsroom::MeetupsTitle)
                .required()
                .max_length(255),
            Select::new(Meetup::kind)
                .label(Newsroom::MeetupsKind)
                .enum_options()
                .required(),
            DateTimePicker::new(Meetup::starts_at)
                .label(Newsroom::MeetupsStartsAt)
                .required()
                .timezone("Asia/Ho_Chi_Minh"),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((
                IconColumn::new(Meetup::kind)
                    .label(Newsroom::VenuesKind)
                    .icons([
                        (MeetupKind::Talk, Icon::Presentation),
                        (MeetupKind::Workshop, Icon::Hammer),
                        (MeetupKind::Social, Icon::Coffee),
                    ])
                    .colors([
                        (MeetupKind::Talk, Color::Info),
                        (MeetupKind::Workshop, Color::Warning),
                        (MeetupKind::Social, Color::Success),
                    ]),
                TextColumn::new(Meetup::title)
                    .label(Newsroom::MeetupsTitle)
                    .searchable(),
                TextColumn::new(Meetup::starts_at)
                    .label(Newsroom::MeetupsStartsAt)
                    .date_time()
                    .sortable(),
                TextColumn::new(Meetup::reserved_seats)
                    .label(Newsroom::VenuesReserved)
                    .numeric(0),
            ))
            .default_sort(Meetup::starts_at, SortDirection::Desc)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<CancelMeetup>().add::<DeleteAction>()
    }
}
