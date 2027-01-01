use halogen::action::{
    ActionGroup, Actions, Attribute, BulkActions, ClientAction, DeleteAction, DeleteBulkAction, EditAction,
    ReplicateAction,
};
use halogen::ai::AiAccess;
use halogen::entries::{
    FileEntry, IconEntry, ImageEntry, Infolist, ProgressEntry, RepeatableEntry, TableColumn, TextEntry,
};
use halogen::form::{
    self, Callout, CheckboxList, DateRangePicker, DateTimePicker, FileUpload, FileVisibility, Flex, Form, FormActions,
    FormData, FormState, Group, Hidden, Operation, Repeater, RichEditor, RichEditorTool, Section, Select, SplitKey,
    TagsInput, TextInput, TimePicker, Toggle, ToggleButtons, field, outer_field,
};
use halogen::i18n::{Label, timezone};
use halogen::relation_manager::RelationManagers;
use halogen::table::{
    Alignment, Calendar, ContainerSize, Count, DateStyle, FontWeight, IconColumn, IconSize, ImageColumn, Indicator,
    Planner, PlannerView, ProgressColumn, QueryFilter, Responsive, Sort, SortDirection, Table, TextColumn, TextSize,
};
use halogen::{Badge, Color, HasDescription, HasLabel, Icon, Status, SubNavigation, ability};
use halogen_barcodes::{Barcode, BarcodeFormat};
use halogen_maps::Coordinates;
use halogen_media_library::{MediaCollection, MediaUpload};
use laravel::db::{Builder, Direction, expr};
use laravel::lang;
use laravel::time::tz::TimeZone;
use laravel::time::{Dates, RoundMode, Timestamp, ToSpan, Unit, ZonedDateTimeRound};
use laravel::validation::Rule;
use serde::{Deserialize, Serialize};

use crate::admin::actions::{AddSpeakers, AddSpeakersToSelected, HandBackRoom, PasteAgenda, TestStream, UploadSlides};
use crate::admin::navigation::Desk;
use crate::admin::photos::meetup_photos;
use crate::admin::relation_managers::MeetupIssuesRelationManager;
use crate::admin::resources::AgendaItemResource;
use crate::admin::resources::venues::booking_form;
use crate::admin::room_return::room_return;
use crate::admin::topics::topics;
use crate::models::{AgendaItem, Audience, Level, Meetup, MeetupKind, MeetupPolicy, Speaker, User, Venue};

/// Meetups run on Hanoi time, whatever the organiser's own zone.
const TIMEZONE: &str = "Asia/Ho_Chi_Minh";

/// The languages that meetups are held in, by their codes, in English, which `lang` translates.
const LANGUAGES: [(&str, &str); 6] = [
    ("vi", "Vietnamese"),
    ("en", "English"),
    ("zh", "Chinese"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("fr", "French"),
];

/// The "Near a place" filter's form: a pin on the map, and how far around it the organizer looks.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Near {
    pub latitude: f64,
    pub longitude: f64,
    pub km: i32,
}

/// The levels as the level select offers them, each with its label.
fn levels<const N: usize>(levels: [Level; N]) -> [(Level, Label); N] {
    levels.map(|level| (level, level.label()))
}

/// The badge of the meetups of the next seven days, which organisers and writers plan around.
pub async fn week_badge() -> laravel::Result<Option<Badge>> {
    let today = laravel::now().with_time_zone(timezone()).date();
    let from = today.to_zoned_datetime(timezone())?.start_of_day()?.timestamp();
    let to = today
        .plus(7.days())
        .to_zoned_datetime(timezone())?
        .start_of_day()?
        .timestamp();
    let meetups = Meetup::query()
        .filter(Meetup::starts_at.ge(from) & Meetup::starts_at.lt(to))
        .count()
        .await?;
    Ok((meetups > 0).then(|| Badge::new(meetups).tooltip("Meetups this week")))
}

// The talks keep the color of the calendar and the planner.
fn kind_color(meetup: &Meetup) -> Option<Color> {
    match meetup.kind {
        MeetupKind::Talk => None,
        MeetupKind::Workshop => Some(Color::Warning),
        MeetupKind::Social => Some(Color::Success),
    }
}

/// The meetups whose venue is in the square that reaches `km` to each side of the place.
fn near(query: Builder<Meetup>, _user: &User, near: &Near) -> Builder<Meetup> {
    // A degree of latitude is 111.32 km, and one of longitude narrows toward the poles.
    let north = f64::from(near.km) / 111.32;
    let east = north / near.latitude.to_radians().cos();
    query.has_where(
        Meetup::venue,
        Venue::latitude.ge(near.latitude - north)
            & Venue::latitude.le(near.latitude + north)
            & Venue::longitude.ge(near.longitude - east)
            & Venue::longitude.le(near.longitude + east),
    )
}

/// The magazine's talks, workshops and socials, at a venue or online. Moderators run their
/// logistics; the agenda is the editors' programme, which `AgendaItemPolicy` guards slot by slot.
/// Its list is one of the widest, so its pages take the window's whole width.
#[halogen::resource(
    model = Meetup,
    policy = MeetupPolicy,
    model_label = "meetup",
    plural_model_label = "meetups",
    navigation_label = "Meetups",
    without_tenant_scope,
    navigation_icon = Icon::CalendarDays,
    navigation_group = Desk::Events,
    navigation_sort = 1,
    record_title_attribute = Meetup::title,
    globally_searchable_attributes = [Meetup::title]
)]
impl halogen::ResourceHooks for MeetupResource {
    async fn navigation_badge(_user: &User, _: &()) -> laravel::Result<Option<Badge>> {
        week_badge().await
    }

    /// Registration closes as long before a meetup as it did, when an organiser moves it on the calendar.
    async fn mutate_before_save(
        data: &mut FormData<Meetup>,
        meetup: &Meetup,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<()> {
        if let (Some(starts_at), None, Some(closes_at)) = (
            data.get(Meetup::starts_at),
            data.get(Meetup::registration_closes_at),
            meetup.registration_closes_at,
        ) {
            let closes_at = closes_at + starts_at.duration_since(meetup.starts_at);
            data.insert(Meetup::registration_closes_at, Some(closes_at));
        }
        Ok(())
    }

    /// The details of a meetup that the global search finds: where and when, which tell this month's
    /// meetup from last month's of the same title.
    fn modify_global_search_query(query: Builder<Meetup>, _search: &str) -> Builder<Meetup> {
        query.with(Meetup::venue)
    }

    fn global_search_result_details(meetup: &Meetup) -> Vec<(Label, String)> {
        let venue = meetup
            .venue
            .as_ref()
            .map_or_else(|| lang::get!("Online"), |venue| venue.name.clone());
        let date = meetup
            .starts_at
            .to_zoned_datetime(timezone())
            .strftime("%-d %b %Y, %H:%M");
        vec![("Venue".into(), venue), ("Date".into(), date.to_string())]
    }

    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.table_of_contents()
            .components([Flex::new().from(ContainerSize::Xl3).schema((
                Group::new().schema((
                    Section::new("Details").schema((
                        TextInput::new(Meetup::title).required().max_length(255).autofocus(),
                        ToggleButtons::new(Meetup::kind)
                            .enum_options()
                            .enum_colors()
                            .enum_icons()
                            .default(MeetupKind::Talk)
                            .grouped(),
                        // The website shows the blurb, so its images keep their public URLs, and it links the chapter's
                        // calendar feed for subscribers' calendar apps.
                        RichEditor::new(Meetup::description)
                            .toolbar_buttons(&[
                                &[RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                                &[RichEditorTool::BulletList],
                                &[RichEditorTool::AttachFiles],
                            ])
                            .link_protocols(["webcal"])
                            .file_attachments_disk("public")
                            .file_attachments_directory("meetups")
                            .file_attachments_visibility(FileVisibility::Public),
                    )),
                    Section::new("When and where").columns(2).schema((
                        // Venues book their rooms by the quarter hour, and the registration closes on one too.
                        DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)
                            .label("When")
                            .hidden_label()
                            .start_label("Starts at")
                            .end_label("Ends at")
                            .timezone(TIMEZONE)
                            .minutes_step(15)
                            .column_span_full(),
                        DateTimePicker::new(Meetup::registration_closes_at)
                            .timezone(TIMEZONE)
                            .minutes_step(15)
                            .before_or_equal(Meetup::starts_at)
                            .helper_text("No later than the start"),
                        Toggle::new(Meetup::online).default(false).column_span_full(),
                        Select::relationship(Meetup::venue_id, Venue::name)
                            .label("Venue")
                            .preload()
                            .option_label_with(|venue: &Venue| format!("{} ({})", venue.name, venue.city))
                            // A moderator books a new venue from the meetup with what the night needs, or fixes
                            // one's details.
                            .create_option_form_with(booking_form)
                            .edit_option_form()
                            .hidden_when(field(Meetup::online).is_true())
                            .prohibited_if(Meetup::online, true)
                            .after_state_updated(fill_capacity)
                            .column_span_full(),
                        Group::new()
                            .visible_when(field(Meetup::online).is_true())
                            .column_span_full()
                            .schema((
                                // The organiser checks the stream answers before sharing its address.
                                Callout::new("Online meetups are recorded")
                                    .description("Attendees agree to the recording when they join the stream")
                                    .status(Status::Info)
                                    .footer_actions(FormActions::new().add::<TestStream>()),
                                TextInput::new(Meetup::stream_url)
                                    .label("Stream URL")
                                    .url()
                                    .starts_with(["https://"])
                                    .validation_attribute("stream address")
                                    .required()
                                    .max_length(255),
                            )),
                        // The RTMP key is written, never sent back to the browser, and masked in write events.
                        TextInput::new(Meetup::stream_key)
                            .password()
                            .revealable()
                            .max_length(255)
                            .visible_when(field(Meetup::online).is_true().and(field(Meetup::stream_url).filled()))
                            .column_span_full(),
                    )),
                    Section::new("Programme")
                        // A running order that arrives by mail needn't be typed again.
                        .header_actions(FormActions::new().add::<PasteAgenda>())
                        .schema((
                            // Guest speakers have no account; a keynote speaker leaves an email. No two speakers
                            // share a GitHub account, and the event page shows each one's headshot. The organisers
                            // drag the speakers into the order they take the stage, which their numbers show, and copy a
                            // keynote speaker's email to write to them about the night.
                            Repeater::new(Meetup::speakers)
                                .schema(|speaker: Form<Speaker>| {
                                    speaker.columns(2).components((
                                        TextInput::new(Speaker::name).required().max_length(100),
                                        TextInput::new(Speaker::topic).required().max_length(255),
                                        TextInput::new(Speaker::minutes).required().min_value(5).max_value(120),
                                        TextInput::new(Speaker::github)
                                            .label("GitHub")
                                            .validation_attribute("GitHub account")
                                            .alpha_dash()
                                            .max_length(39)
                                            .prefix("github.com/")
                                            .distinct(),
                                        // A social evening has guests and no keynote.
                                        Toggle::new(Speaker::keynote)
                                            .hidden_when(outer_field(Meetup::kind).eq("social")),
                                        TextInput::new(Speaker::email)
                                            .email()
                                            .required_if_accepted(Speaker::keynote),
                                        FileUpload::new(Speaker::headshot)
                                            .avatar()
                                            .disk("public")
                                            .directory("speakers")
                                            .visibility(FileVisibility::Public)
                                            .max_size(1024),
                                    ))
                                })
                                .item_label(Speaker::name)
                                .item_numbers()
                                .extra_item_actions([ClientAction::copy("Copy email", Speaker::email)
                                    .label("Copy email")
                                    .icon(Icon::Mail)])
                                .add_action_label("Add speaker")
                                .max_items(8)
                                .cloneable()
                                .collapsible(),
                            // The agenda's slots are records of their own, which the meetup's save writes in order. A
                            // slot is three short values, so the agenda reads as a running order: one tight row each.
                            Repeater::has_many(Meetup::agenda_items)
                                .schema(|slot: Form<AgendaItem>| {
                                    slot.components((
                                        TextInput::new(AgendaItem::title).required().max_length(255),
                                        TimePicker::new(AgendaItem::starts_at).required().minutes_step(5),
                                        TextInput::new(AgendaItem::minutes).min_value(5).max_value(240),
                                    ))
                                })
                                .table([
                                    form::TableColumn::new("Title").mark_as_required(),
                                    form::TableColumn::new("Starts at").mark_as_required().width("10rem"),
                                    form::TableColumn::new("Minutes").width("8rem"),
                                ])
                                .compact()
                                .label("Agenda")
                                .item_label(AgendaItem::title)
                                .add_action_label("Add slot")
                                .order_column(AgendaItem::position)
                                .after_state_updated(settle_agenda)
                                .max_items(12)
                                .cloneable(),
                        )),
                    Section::new("Files").columns(2).schema((
                        // The event page offers each deck under the name its speaker gave it.
                        FileUpload::new(Meetup::slides)
                            .disk("public")
                            .directory("slides")
                            .accepted_file_types(["application/pdf"])
                            .max_size(20_480)
                            .store_file_names_in(Meetup::slide_names)
                            .downloadable()
                            .openable(),
                        Hidden::new(Meetup::slide_names),
                        // The night's photos, which the event page shows after the meetup, in the organiser's order.
                        MediaUpload::related("photos", meetup_photos()).label("Photos"),
                    )),
                    // The caretaker signs on the meetup's page. Here an editor clears a signature given by mistake.
                    Section::new("Room return")
                        .description("The venue's caretaker signs once the evening is over")
                        .hidden_on(Operation::Create)
                        .visible_when(field(Meetup::online).is_true().not())
                        .schema([room_return().field()]),
                )),
                Group::new().without_grow().schema((
                    Section::new("Seats and price").columns(Responsive::new(2)).schema((
                        TextInput::new(Meetup::capacity)
                            .min_value(1)
                            .placeholder("Unlimited")
                            .column_span_full(),
                        // Sponsors' seats come out of the room's capacity, which an unlimited meetup lacks.
                        TextInput::new(Meetup::reserved_seats)
                            .min_value(0)
                            .default(0)
                            .lte(Meetup::capacity)
                            .visible_when(field(Meetup::capacity).filled())
                            .column_span_full(),
                        // The organiser sees at once when the sponsors' seats leave none for public registration.
                        Callout::new("Sponsors hold every seat")
                            .description("Public registration has no seats left until the capacity grows")
                            .status(Status::Warning)
                            .visible_when(field(Meetup::reserved_seats).gte(field(Meetup::capacity)))
                            .column_span_full(),
                        Select::new(Meetup::paid).boolean().label("Paid entry").default(false),
                        TextInput::new(Meetup::price)
                            .money("VND")
                            .min_value(10_000)
                            .multiple_of(1_000)
                            .required_when(field(Meetup::paid).is_true())
                            .disabled_when(field(Meetup::paid).is_true().not())
                            .prohibited_unless(Meetup::paid, true),
                    )),
                    Section::new("Audience").schema((
                        // Masterclasses are by invitation: the form shows the level but can't choose it.
                        Select::new(Meetup::level)
                            .options(levels([Level::Open]))
                            .option_groups([
                                ("Hands-on", levels([Level::Beginner, Level::Intermediate])),
                                ("Deep dives", levels([Level::Advanced, Level::Masterclass])),
                            ])
                            .disabled_options_with(|level| level == "masterclass")
                            .default(Level::Open),
                        Select::new(Meetup::languages)
                            .options(LANGUAGES)
                            .multiple()
                            .searchable()
                            .min_items(1)
                            .max_items(3)
                            // The first language is the one the meetup is held in.
                            .reorderable()
                            .default(["vi"]),
                        CheckboxList::new(Meetup::audiences)
                            .enum_options()
                            .descriptions(Audience::descriptions())
                            .bulk_toggleable(),
                    )),
                    Section::new("Discovery").schema((
                        // The editors' topics in the reader's language, which the list filters by.
                        topics()
                            .input("topics")
                            .new_tags_for(ability!(MeetupPolicy::create_topics))
                            .empty_message("No topics match."),
                        // The announcements' hashtags: one word each, split as they're typed.
                        TagsInput::new(Meetup::hashtags)
                            .suggestions(["rust", "laravel", "react", "postgres", "ai"])
                            .tag_prefix("#")
                            .split_keys([SplitKey::Space, SplitKey::Comma])
                            .color(Color::Info)
                            .max_items(6)
                            .tag_rules([Rule::alpha_dash(), Rule::max_length(30)]),
                        TagsInput::separated(Meetup::keywords, ","),
                    )),
                )),
            ))])
    }

    /// The meetup as its organisers read it: what it is and for whom, when on Hanoi time and where,
    /// and its guest speakers in the order they take the stage, as the rows of a running order.
    fn infolist(infolist: Infolist<Meetup>) -> Infolist<Meetup> {
        infolist.columns(2).components((
            TextEntry::new(Meetup::title)
                .hidden_label()
                .size(TextSize::Large)
                .weight(FontWeight::SemiBold)
                .column_span_full(),
            TextEntry::new(Meetup::kind).badge().enum_labels().enum_colors(),
            TextEntry::new(Meetup::level).enum_labels(),
            TextEntry::new(Meetup::starts_at)
                .label("Starts")
                .date_time()
                .date_style(DateStyle::Long)
                .timezone(TIMEZONE),
            TextEntry::new(Meetup::ends_at)
                .label("Ends")
                .time()
                .timezone(TIMEZONE)
                .placeholder("Open end"),
            TextEntry::relationship(Meetup::venue, Venue::name)
                .label("Venue")
                .icon(Icon::MapPin)
                .placeholder("Online only")
                .peek_with(|venue| {
                    venue
                        .entry(Venue::address)
                        .entry(Venue::city)
                        .entry(Venue::capacity)
                        .entry(Venue::phone)
                }),
            IconEntry::new(Meetup::online)
                .boolean()
                .labels([(true, "Streamed"), (false, "In the room only")]),
            TextEntry::new(Meetup::capacity).numeric(0).placeholder("Unlimited"),
            // The desk prints this page for the room's door, where a guest's phone opens the stream.
            Barcode::computed(|meetup: &Meetup| meetup.stream_url.clone().unwrap_or_default())
                .format(BarcodeFormat::QrCode)
                .label("Watch the stream")
                .without_text()
                .entry("stream_code")
                .visible_with(|meetup: &Meetup| meetup.online && meetup.stream_url.is_some()),
            ProgressEntry::new(Meetup::reserved_seats)
                .max(Meetup::capacity)
                .thresholds([(50, Color::Warning), (100, Color::Danger)]),
            topics().entry("topic_names").label("Topics").placeholder("No topics"),
            TextEntry::new(Meetup::hashtags).badge().placeholder("No hashtags"),
            TextEntry::new(Meetup::keywords)
                .separator(",")
                .badge()
                .color(Color::Gray)
                .placeholder("No keywords"),
            ImageEntry::related::<MediaCollection<Meetup>>("photos")
                .square()
                .wrap()
                .column_span_full(),
            // Who took the room back, should the venue ask later what state it was in.
            room_return()
                .entry()
                .visible_with(Meetup::has_used_its_room)
                .column_span_full(),
            // An organiser checks each deck, by its speaker's own name for it, before the event page links to it.
            FileEntry::new(Meetup::slides)
                .disk("public")
                .file_names(Meetup::slide_names)
                .placeholder("No slides")
                .column_span_full(),
            RepeatableEntry::new(Meetup::speakers)
                .placeholder("No guest speakers")
                .schema((
                    TextEntry::new(Speaker::name).weight(FontWeight::Medium),
                    TextEntry::new(Speaker::topic),
                    TextEntry::new(Speaker::minutes).suffix(" min"),
                    IconEntry::new(Speaker::keynote)
                        .boolean()
                        .labels([(true, "Keynote"), (false, "Talk")])
                        .icon_only(),
                ))
                .table([
                    TableColumn::new("Speaker"),
                    TableColumn::new("Topic"),
                    TableColumn::new("Slot").alignment(Alignment::End).width("6rem"),
                    TableColumn::new("Keynote")
                        .hidden_header_label()
                        .alignment(Alignment::Center)
                        .width("4rem"),
                ])
                .column_span_full(),
        ))
    }

    /// The organisers' plan of the coming meetups. A meetup called off shows its date in red, with
    /// the reason on hover; the bar of the seats that the sponsors hold turns amber once they hold
    /// half of the room, and red once they hold all of it; and the audiences show as
    /// icons, the topics as badges in the reader's language, the hashtags as bullet points that open
    /// to the whole list, and the event page's keywords as badges. The list filters by topic.
    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((
                // The night's first photos beside its title, as the event page leads with them.
                ImageColumn::related("photos", meetup_photos())
                    .image_size(32)
                    .limit(3)
                    .toggleable(),
                TextColumn::new(Meetup::title).sortable().searchable().card_title(),
                TextColumn::new(Meetup::kind)
                    .badge()
                    .enum_labels()
                    .colors([
                        (MeetupKind::Workshop, Color::Warning),
                        (MeetupKind::Social, Color::Success),
                    ])
                    .color(Color::Info)
                    .card_badge(),
                TextColumn::relationship(Meetup::venue, Venue::name)
                    .label("Venue")
                    .icon(Icon::MapPin)
                    .sortable()
                    .searchable()
                    .card_meta(),
                // An organiser checks a streamed meetup's stream from the list, beside the open page, and
                // sees how many of the meetups they plan stream and how many fill a room alone.
                IconColumn::new(Meetup::online)
                    .label("Where")
                    .true_icon(Icon::Video)
                    .false_icon(Icon::MapPin)
                    .true_color(Color::Info)
                    .false_color(Color::Gray)
                    .labels([(true, "Streamed"), (false, "In the room only")])
                    .icon_only()
                    .url_with(|meetup: &Meetup| meetup.stream_url.clone().filter(|_| meetup.online))
                    .open_url_in_new_tab()
                    .summarize(Count::new().icons())
                    .toggleable_hidden_by_default(),
                TextColumn::new(Meetup::starts_at)
                    .date_time()
                    .sortable()
                    .color_with(|meetup: &Meetup| meetup.cancelled_at.map(|_| Color::Danger))
                    .icon_with(|meetup: &Meetup| meetup.cancelled_at.map(|_| Icon::CalendarX))
                    .tooltip_with(|meetup: &Meetup| meetup.cancellation_reason.clone())
                    .card_meta(),
                TextColumn::new(Meetup::ends_at)
                    .label("Ends")
                    .time()
                    .toggleable_hidden_by_default(),
                ProgressColumn::new(Meetup::reserved_seats)
                    .max(Meetup::capacity)
                    .thresholds([(50, Color::Warning), (100, Color::Danger)])
                    .description_with(|meetup: &Meetup| meetup.capacity.is_none().then(|| lang::get!("Unlimited")))
                    .card_meta(),
                TextColumn::new(Meetup::price)
                    .money("VND")
                    .placeholder("Free")
                    .toggleable_hidden_by_default(),
                TextColumn::new(Meetup::languages)
                    .language_name()
                    .list()
                    .limit_list(2)
                    .toggleable_hidden_by_default(),
                IconColumn::exists(Meetup::agenda_items).label("Agenda"),
            ))
            .columns((
                IconColumn::list(Meetup::audiences)
                    .icons([
                        (Audience::Beginners, Icon::Sprout),
                        (Audience::Experts, Icon::Award),
                        (Audience::Students, Icon::GraduationCap),
                        (Audience::Teams, Icon::Users),
                    ])
                    .size(IconSize::Small)
                    .toggleable_hidden_by_default(),
                topics()
                    .column("topic_names")
                    .label("Topics")
                    .toggleable_hidden_by_default(),
                TextColumn::new(Meetup::hashtags)
                    .bulleted()
                    .limit_list(2)
                    .expandable_limited_list()
                    .toggleable_hidden_by_default(),
                TextColumn::new(Meetup::keywords)
                    .separator(",")
                    .badge()
                    .toggleable_hidden_by_default(),
            ))
            .filters((
                // On by default: organisers plan ahead.
                QueryFilter::new("upcoming")
                    .label("Upcoming")
                    .toggle()
                    .default()
                    .scope(|query: Builder<Meetup>| query.filter(Meetup::starts_at.ge(Timestamp::now()))),
                // Two nights in one city share its readers, so an organizer looks around a place before booking it.
                QueryFilter::new("near")
                    .label("Near a place")
                    .schema(|form: Form<Near>| {
                        form.components((
                            Coordinates::new(Near::latitude, Near::longitude)
                                .center(21.0285, 105.8542)
                                .zoom(10)
                                .required()
                                .picker(),
                            TextInput::new(Near::km)
                                .label("Within")
                                .required()
                                .integer()
                                .min_value(1)
                                .max_value(1000)
                                .suffix("km")
                                .helper_text("Measured from the pin"),
                        ))
                    })
                    .query_with(near)
                    .indicators_with(|near: &Near| {
                        vec![
                            Indicator::new(lang::get!(
                                "Within :km km of :lat, :lng",
                                km = near.km,
                                lat = near.latitude,
                                lng = near.longitude
                            ))
                            .removable(),
                        ]
                    }),
                topics().filter::<User>("topics").label("Topics"),
            ))
            // Organisers look up what is on in a city, which the list shows only as the venue's name, and the
            // meetup of a talk on its agenda.
            .searchable(((Meetup::venue, Venue::city), (Meetup::agenda_items, AgendaItem::title)))
            // Organisers spread the nights over the month, and drag one to the day that the venue has free. A workshop and
            // a social, as their titles say, stand out from the talks.
            .calendar(
                Calendar::new(Meetup::starts_at)
                    .end(Meetup::ends_at)
                    .title(Meetup::title)
                    .color(Color::custom("chlorine"))
                    .color_with(kind_color),
            )
            // Before they book a venue, they look at which nights of the month it is taken.
            .planner(
                Planner::new(Meetup::starts_at)
                    .end(Meetup::ends_at)
                    .relationship(Meetup::venue_id, Venue::name)
                    .title(Meetup::title)
                    .color(Color::custom("chlorine"))
                    .color_with(kind_color)
                    .default_view(PlannerView::Month),
            )
            // Those still to come, the soonest first, then the cancelled ones, then those past.
            .default_sort_by([Sort::named("next_occurrence", SortDirection::Asc).order_with(
                |query: Builder<Meetup>, direction: Direction| {
                    query
                        .order_by(expr(Meetup::starts_at.lt(Timestamp::now())).order(direction))
                        .order_by(expr(Meetup::cancelled_at.is_not_null()).order(direction))
                        .order_by(Meetup::starts_at.expr().order(direction))
                },
            )])
    }

    /// Most meetups come back monthly, so an organiser plans the next one from this one: the same
    /// meetup a month later, with its agenda and without this month's slides.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<AddSpeakers>().add::<UploadSlides>().group(
            ActionGroup::new()
                .add::<EditAction>()
                .add_with::<ReplicateAction>(|definition| {
                    definition
                        .label("Duplicate as next month's meetup")
                        .modal_description("Slides and photos aren't copied")
                        .copied_items(Meetup::agenda_items)
                        .excluded_attributes([Attribute::related_value("photos")])
                        .mutate_record_data_with(|data, meetup: &Meetup| {
                            let next_month = |at: Timestamp| at.plus(1.month());
                            data.insert(Meetup::starts_at, next_month(meetup.starts_at));
                            data.insert(Meetup::ends_at, meetup.ends_at.map(next_month));
                            data.insert(
                                Meetup::registration_closes_at,
                                meetup.registration_closes_at.map(next_month),
                            );
                        })
                })
                .add::<DeleteAction>(),
        )
    }

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<HandBackRoom>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<AddSpeakersToSelected>().add::<DeleteBulkAction>()
    }

    /// A meetup's pages: its details, its logistics, and its programme, whose slots are records of
    /// their own under the meetup.
    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.view().edit().resource::<AgendaItemResource>()
    }

    /// The programme under the meetup's details on its View page, as the Agenda page lists it, with
    /// that page's columns, actions and policy. The edit form writes the slots itself, so the edit
    /// page leaves it out. Beside it, the newsletter's issues that announce the meetup.
    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers
            .resource_with::<AgendaItemResource>(|agenda| agenda.hidden_on(Operation::Edit))
            .add::<MeetupIssuesRelationManager>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}

/// Fits the meetup to an agenda that its organiser changes.
async fn settle_agenda(state: &mut FormState<Meetup>, _user: &User) -> laravel::Result<()> {
    move_overlapping(state);
    extend_end(state)
}

/// A slot that starts before the one above it ends moves to that end, up to midnight. A break that the
/// organiser left stays.
fn move_overlapping(state: &mut FormState<Meetup>) {
    let mut end = None;
    for slot in state.items_mut(Meetup::agenda_items).iter_mut() {
        let Some(mut starts_at) = slot.get(AgendaItem::starts_at) else {
            continue;
        };
        if let Some(end) = end
            && starts_at < end
        {
            starts_at = end;
            slot.set(AgendaItem::starts_at, starts_at);
        }
        let minutes = slot.get(AgendaItem::minutes).flatten().unwrap_or_default();
        end = starts_at.checked_add(minutes.minutes()).ok();
    }
}

/// An agenda that runs past the meetup's end moves it, to the quarter hour that the venue is booked by.
fn extend_end(state: &mut FormState<Meetup>) -> laravel::Result<()> {
    let Some(starts_at) = state.get(Meetup::starts_at) else {
        return Ok(());
    };
    let day = starts_at.to_zoned_datetime(TimeZone::get(TIMEZONE)?).start_of_day()?;
    let quarter = ZonedDateTimeRound::new()
        .smallest(Unit::Minute)
        .increment(15)
        .mode(RoundMode::Ceil);
    let mut last = None;
    for slot in state.items(Meetup::agenda_items) {
        if let Some(at) = slot.get(AgendaItem::starts_at) {
            let minutes = slot.get(AgendaItem::minutes).flatten().unwrap_or_default();
            let ends_at = day.with().time(at).build()?.checked_add(minutes.minutes())?;
            last = last.max(Some(ends_at.round(quarter)?.timestamp()));
        }
    }
    if last > state.get(Meetup::ends_at).flatten() {
        state.set(Meetup::ends_at, last);
    }
    Ok(())
}

/// A meetup fills the room it's held in: choosing a venue sets the capacity to the room's, which the
/// organiser can still lower for a smaller event.
async fn fill_capacity(state: &mut FormState<Meetup>, _user: &User) -> laravel::Result<()> {
    if let Some(venue) = state.get(Meetup::venue_id).flatten()
        && let Some(venue) = Venue::find(venue).await?
    {
        state.set(Meetup::capacity, venue.capacity);
    }
    Ok(())
}
