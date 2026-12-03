use halogen::action::{ActionGroup, Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction};
use halogen::custom::CustomField;
use halogen::form::{
    Builder, Callout, CheckboxList, ColorPicker, Fieldset, Form, Group, KeyValue, MarkdownEditor, Repeater, RichEditor,
    Select, TagsInput, TextInput, TimePicker, Toggle, ToggleButtons, field,
};
use halogen::table::{Table, TextColumn};
use halogen::{Color, Icon, Status};

use crate::admin::actions::{AddSpeakers, AddSpeakersToSelected};
use crate::admin::components::{MapPicker, MapPickerProps};
use crate::models::{AgendaBlock, AgendaItem, HeadingBlock, Meetup, MeetupPolicy, Speaker, TalkBlock};

const KINDS: [(&str, &str); 3] = [("talk", "Talk"), ("workshop", "Workshop"), ("social", "Social")];
const LANGUAGES: [(&str, &str); 4] = [
    ("en", "English"),
    ("vi", "Vietnamese"),
    ("fr", "French"),
    ("de", "German"),
];

#[halogen::resource(model = Meetup, policy = MeetupPolicy, navigation_icon = Icon::Calendar, navigation_group = "Community", record_title_attribute = "title")]
impl MeetupResource {
    /// The stream's address is in a group that only an online meetup shows, so an in-person
    /// meetup neither requires nor writes it.
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required().max_length(255),
            ToggleButtons::new(Meetup::kind)
                .options(KINDS)
                .colors([("workshop", Color::Warning), ("social", Color::Success)])
                .icons([
                    ("talk", Icon::Presentation),
                    ("workshop", Icon::Hammer),
                    ("social", Icon::Coffee),
                ])
                .default("talk")
                .grouped(),
            Group::new().columns(2).schema((
                TimePicker::new(Meetup::starts_at).required().without_seconds(),
                TimePicker::new(Meetup::ends_at).without_seconds(),
            )),
            ColorPicker::new(Meetup::color).helper_text("Its color on the calendar."),
            Fieldset::new("Discovery").schema((
                TagsInput::new(Meetup::topics).suggestions(["rust", "laravel", "react"]),
                TagsInput::separated(Meetup::keywords, ",").helper_text("Separate keywords with commas."),
            )),
            Toggle::new(Meetup::online),
            Group::new()
                .visible_when(field(Meetup::online).is_true())
                .column_span_full()
                .schema((
                    Callout::new("Online meetups are recorded")
                        .description("Attendees agree to the recording when they join the stream.")
                        .status(Status::Info),
                    TextInput::new(Meetup::stream_url).label("Stream URL").url().required(),
                )),
            KeyValue::new(Meetup::details)
                .key_label("Detail")
                .value_placeholder("Hall A")
                .column_span_full(),
            // Masterclasses are by invitation, so the form shows the level but can't choose it.
            Select::new(Meetup::level)
                .options([("open", "Open to all")])
                .option_groups([
                    (
                        "Hands-on",
                        vec![("beginner", "Beginner"), ("intermediate", "Intermediate")],
                    ),
                    (
                        "Deep dives",
                        vec![("advanced", "Advanced"), ("masterclass", "Masterclass")],
                    ),
                ])
                .disable_option_when(|level| level == "masterclass")
                .default("open"),
            Select::new(Meetup::languages)
                .options(LANGUAGES)
                .multiple()
                .min_items(1)
                .max_items(3)
                .default(["en"]),
            Select::new(Meetup::paid).boolean().label("Paid entry").default(false),
            CheckboxList::new(Meetup::audiences)
                .enum_options()
                .columns(2)
                .bulk_toggleable()
                .column_span_full(),
            // A keynote speaker must leave an email, which each speaker's own toggle decides.
            Repeater::new(Meetup::speakers)
                .schema(|speaker: Form<Speaker>| {
                    speaker.columns(2).components((
                        TextInput::new(Speaker::name).required().max_length(100),
                        TextInput::new(Speaker::topic).required(),
                        TextInput::new(Speaker::minutes).required().min_value(5).max_value(120),
                        Toggle::new(Speaker::keynote),
                        TextInput::new(Speaker::email)
                            .email()
                            .required_when(field(Speaker::keynote).is_true())
                            .column_span_full(),
                    ))
                })
                .item_label(Speaker::name)
                .add_action_label("Add speaker")
                .max_items(8)
                .cloneable()
                .collapsible()
                .column_span_full(),
            // The agenda's slots are records of their own, which the meetup's save writes in order.
            Repeater::has_many(Meetup::agenda_items)
                .schema(|slot: Form<AgendaItem>| {
                    slot.columns(2).components((
                        TextInput::new(AgendaItem::title).required().max_length(100),
                        TextInput::new(AgendaItem::minutes).min_value(5).max_value(240),
                    ))
                })
                .label("Agenda")
                .item_label(AgendaItem::title)
                .add_action_label("Add slot")
                .order_column(AgendaItem::position)
                .max_items(12)
                .cloneable()
                .column_span_full(),
        ))
        // The `local` disk is private: the editor shows the images through signed URLs that expire.
        .components((
            RichEditor::new(Meetup::description)
                .file_attachments_disk("local")
                .file_attachments_directory("meetups")
                .column_span_full(),
            MarkdownEditor::new(Meetup::notes).max_length(10_000).column_span_full(),
        ))
        .components((Builder::new(Meetup::agenda)
            .block(AgendaBlock::heading, |heading| {
                heading.components((TextInput::new(HeadingBlock::content).required().max_length(100),))
            })
            .block(AgendaBlock::talk, |talk| {
                talk.columns(2).components((
                    TextInput::new(TalkBlock::title).required(),
                    TextInput::new(TalkBlock::minutes)
                        .required()
                        .min_value(5)
                        .max_value(120),
                    TextInput::new(TalkBlock::speaker).column_span_full(),
                ))
            })
            .add_action_label("Add to agenda")
            .max_items(20)
            .cloneable()
            .collapsible()
            .column_span_full(),))
        // A field whose control is the host's own React, with props typed by `MapPickerProps`.
        .components((MapPicker::new(
            Meetup::location,
            MapPickerProps {
                center: [21.0285, 105.8542],
                zoom: 13,
            },
        )
        .helper_text("Where the meetup takes place.")
        .column_span_full(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((
            TextColumn::new(Meetup::title).sortable().searchable(),
            TextColumn::new(Meetup::kind).badge().labels(KINDS),
            TextColumn::new(Meetup::starts_at).sortable(),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<AddSpeakers>()
            .group(ActionGroup::new().add::<EditAction>().add::<DeleteAction>())
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<AddSpeakersToSelected>().add::<DeleteBulkAction>()
    }
}
