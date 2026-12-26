use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::form::{DateTimePicker, FileUpload, Form, Hidden, Operation, Select, TextInput};
use halogen::table::{IconColumn, ProgressColumn, SortDirection, Table, TextColumn};
use halogen::{Color, Icon};

use crate::admin::actions::CancelMeetup;
use crate::models::{Meetup, MeetupKind, Venue};

/// The meetups held at a venue, which is what a venue's page is about. Its View page shows them
/// read-only; its edit page books another meetup there, and calls one off when the venue falls
/// through.
#[halogen::relation_manager(
    relationship = Venue::meetups,
    record_title_attribute = Meetup::title,
    title = "Meetups",
    icon = Icon::CalendarDays
)]
impl halogen::RelationManagerHooks for MeetupsRelationManager {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required().max_length(255),
            Select::new(Meetup::kind).enum_options().required(),
            DateTimePicker::new(Meetup::starts_at)
                .required()
                .timezone("Asia/Ho_Chi_Minh"),
            // After an evening there, its decks join it from the venue's page.
            FileUpload::new(Meetup::slides)
                .disk("public")
                .directory("slides")
                .accepted_file_types(["application/pdf"])
                .max_size(20_480)
                .store_file_names_in(Meetup::slide_names)
                .downloadable()
                .openable()
                .hidden_on(Operation::Create),
            Hidden::new(Meetup::slide_names).hidden_on(Operation::Create),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((
                IconColumn::new(Meetup::kind)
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
                TextColumn::new(Meetup::title).searchable(),
                TextColumn::new(Meetup::starts_at).date_time().sortable(),
                ProgressColumn::new(Meetup::reserved_seats)
                    .label("Reserved")
                    .max(Meetup::capacity)
                    .thresholds([(50, Color::Warning), (100, Color::Danger)]),
            ))
            .default_sort(Meetup::starts_at, SortDirection::Desc)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<CancelMeetup>().add::<DeleteAction>()
    }
}
