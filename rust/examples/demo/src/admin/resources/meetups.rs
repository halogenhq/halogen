use halogen::action::{
    ActionGroup, Actions, Attribute, BulkActions, ClientAction, DeleteAction, DeleteBulkAction, EditAction,
    ReplicateAction,
};
use halogen::custom::CustomField;
use halogen::entries::{IconEntry, Infolist, RepeatableEntry, TableColumn, TextEntry};
use halogen::form::{
    self, Callout, CheckboxList, DateRangePicker, DateTimePicker, Fieldset, FileUpload, FileVisibility, Form,
    FormActions, FormState, Group, Hidden, Repeater, RichEditor, RichEditorTool, Select, SplitKey, TagsInput,
    TextInput, TimePicker, Toggle, ToggleButtons, field,
};
use halogen::i18n::{Catalog, Label, timezone};
use halogen::table::{
    Alignment, DateStyle, FontWeight, IconColumn, IconSize, Indicator, QueryFilter, Sort, SortDirection, Table,
    TextColumn, TextSize,
};
use halogen::{Color, HasColor, HasDescription, HasIcon, HasLabel, HasOptions, Icon, Status, SubNavigation, Width};
use halogen_media_library::{MediaThumbnails, MediaUpload};
use laravel::db::{Builder, Direction, expr};
use laravel::time::{Dates, Timestamp, ToSpan};
use laravel::validation::Rule;
use serde::{Deserialize, Serialize};

use crate::admin::actions::{AddSpeakers, AddSpeakersToSelected, TestStream, UploadSlides};
use crate::admin::components::{MapPicker, MapPickerProps};
use crate::admin::navigation::Desk;
use crate::admin::newsroom::Newsroom;
use crate::admin::photos::{meetup_photos, thumbnails};
use crate::admin::resources::AgendaItemResource;
use crate::admin::resources::venues::booking_form;
use crate::admin::topics::topics;
use crate::models::{
    AgendaItem, Audience, Level, Location, Meetup, MeetupKind, MeetupPolicy, Records, Speaker, User, Venue,
};

/// Meetups run on Hanoi time, whatever the organiser's own zone.
const TIMEZONE: &str = "Asia/Ho_Chi_Minh";

/// The languages that meetups are held in, by their codes, named from the staff's catalog.
const LANGUAGES: [(&str, Records); 6] = [
    ("vi", Records::Vietnamese),
    ("en", Records::English),
    ("zh", Records::Chinese),
    ("ja", Records::Japanese),
    ("ko", Records::Korean),
    ("fr", Records::French),
];

/// The "Near a place" filter's form: a pin on the map, and how far around it the organizer looks.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Near {
    pub place: Location,
    pub km: i32,
}

/// The levels as the level select offers them, each with its label.
fn levels<const N: usize>(levels: [Level; N]) -> [(Level, Label); N] {
    levels.map(|level| (level, level.label()))
}

/// The meetups whose venue is in the square that reaches `km` to each side of the place.
fn near(query: Builder<Meetup>, _user: &User, Near { place, km }: &Near) -> Builder<Meetup> {
    // A degree of latitude is 111.32 km, and one of longitude narrows toward the poles.
    let north = f64::from(*km) / 111.32;
    let east = north / place.lat.to_radians().cos();
    let lat = || Venue::location.path("lat");
    let lng = || Venue::location.path("lng");
    query.has_where(
        Meetup::venue,
        lat().ge(place.lat - north)
            & lat().le(place.lat + north)
            & lng().ge(place.lng - east)
            & lng().le(place.lng + east),
    )
}

/// The magazine's talks, workshops and socials, at a venue or online. Moderators run their
/// logistics; the agenda is the editors' programme, which `AgendaItemPolicy` guards slot by slot.
/// Its list is one of the widest, so its pages take the window's whole width.
#[halogen::resource(
    model = Meetup,
    policy = MeetupPolicy,
    model_label = Newsroom::MeetupsModel,
    plural_model_label = Newsroom::MeetupsPlural,
    navigation_label = Newsroom::MeetupsNavigation,
    without_tenant_scope,
    navigation_icon = Icon::CalendarDays,
    navigation_group = Desk::Events,
    navigation_sort = 1,
    record_title_attribute = Meetup::title,
    max_content_width = Width::Full,
    globally_searchable_attributes = [Meetup::title]
)]
impl halogen::ResourceHooks for MeetupResource {
    /// The details of a meetup that the global search finds: where and when, which tell this month's
    /// meetup from last month's of the same title.
    fn modify_global_search_query(query: Builder<Meetup>, _search: &str) -> Builder<Meetup> {
        query.with(Meetup::venue)
    }

    fn global_search_result_details(meetup: &Meetup) -> Vec<(Label, String)> {
        let venue = meetup
            .venue
            .as_ref()
            .map_or_else(|| Newsroom::Online.message(), |venue| venue.name.clone());
        let date = meetup
            .starts_at
            .to_zoned_datetime(timezone())
            .strftime("%-d %b %Y, %H:%M");
        vec![
            (Newsroom::Venue.into(), venue),
            (Newsroom::Date.into(), date.to_string()),
        ]
    }

    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.columns(2)
            .components((
                TextInput::new(Meetup::title)
                    .label(Newsroom::MeetupsTitle)
                    .required()
                    .max_length(255)
                    .column_span_full(),
                ToggleButtons::new(Meetup::kind)
                    .label(Newsroom::MeetupsKind)
                    .options(MeetupKind::options())
                    .colors(MeetupKind::colors())
                    .icons(MeetupKind::icons())
                    .default(MeetupKind::Talk)
                    .grouped(),
                // Masterclasses are by invitation: the form shows the level but can't choose it.
                Select::new(Meetup::level)
                    .label(Newsroom::MeetupsLevel)
                    .options(levels([Level::Open]))
                    .option_groups([
                        (Records::HandsOn, levels([Level::Beginner, Level::Intermediate])),
                        (Records::DeepDives, levels([Level::Advanced, Level::Masterclass])),
                    ])
                    .disabled_options_with(|level| level == "masterclass"),
                Group::new().columns(2).column_span_full().schema((
                    // Venues book their rooms by the quarter hour, and the registration closes on one too.
                    DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)
                        .label(Newsroom::MeetupWhen)
                        .start_label(Newsroom::MeetupsStartsAt)
                        .end_label(Newsroom::MeetupsEndsAt)
                        .timezone(TIMEZONE)
                        .minutes_step(15)
                        .column_span_full(),
                    DateTimePicker::new(Meetup::registration_closes_at)
                        .label(Newsroom::MeetupsRegistrationClosesAt)
                        .timezone(TIMEZONE)
                        .minutes_step(15)
                        .before_or_equal(Meetup::starts_at)
                        .helper_text(Newsroom::MeetupsRegistrationClosesHelp),
                )),
                Toggle::new(Meetup::online).label(Newsroom::MeetupOnline).default(false),
                Select::relationship(Meetup::venue_id, Venue::name)
                    .label(Newsroom::Venue)
                    .preload()
                    .option_label_with(|venue: &Venue| format!("{} ({})", venue.name, venue.city))
                    // A moderator books a new venue from the meetup with what the night needs, or fixes
                    // one's details.
                    .create_option_form_with(booking_form)
                    .edit_option_form()
                    .hidden_when(field(Meetup::online).is_true())
                    .prohibited_if(Meetup::online, true)
                    .after_state_updated(fill_capacity),
                Group::new()
                    .visible_when(field(Meetup::online).is_true())
                    .column_span_full()
                    .schema((
                        // The organiser checks the stream answers before sharing its address.
                        Callout::new(Newsroom::MeetupsRecorded)
                            .description(Newsroom::MeetupsRecordedDescription)
                            .status(Status::Info)
                            .footer_actions(FormActions::new().add::<TestStream>()),
                        TextInput::new(Meetup::stream_url)
                            .label(Newsroom::MeetupsStreamUrl)
                            .url()
                            .starts_with(["https://"])
                            .validation_attribute(Newsroom::MeetupsStreamAddress)
                            .required(),
                    )),
                // The RTMP key is written, never sent back to the browser, and masked in write events.
                TextInput::new(Meetup::stream_key)
                    .label(Newsroom::MeetupsStreamKey)
                    .password()
                    .revealable()
                    .max_length(255)
                    .visible_when(field(Meetup::online).is_true().and(field(Meetup::stream_url).filled()))
                    .column_span_full(),
                TextInput::new(Meetup::capacity)
                    .label(Newsroom::MeetupsCapacity)
                    .min_value(1)
                    .placeholder(Newsroom::MeetupsUnlimited),
                // Sponsors' seats come out of the room's capacity, which an unlimited meetup lacks.
                TextInput::new(Meetup::reserved_seats)
                    .label(Newsroom::MeetupsReservedSeats)
                    .min_value(0)
                    .lte(Meetup::capacity)
                    .visible_when(field(Meetup::capacity).filled()),
                // The organiser sees at once when the sponsors' seats leave none for public registration.
                Callout::new(Newsroom::MeetupsSponsorsHoldAll)
                    .description(Newsroom::MeetupsSponsorsHoldAllDescription)
                    .status(Status::Warning)
                    .visible_when(field(Meetup::reserved_seats).gte(field(Meetup::capacity)))
                    .column_span_full(),
                Select::new(Meetup::paid)
                    .boolean()
                    .label(Newsroom::MeetupsPaid)
                    .default(false),
                TextInput::new(Meetup::price)
                    .label(Newsroom::MeetupsPrice)
                    .money("VND")
                    .min_value(10_000)
                    .multiple_of(1_000)
                    .required_when(field(Meetup::paid).is_true())
                    .disabled_when(field(Meetup::paid).is_true().not())
                    .prohibited_unless(Meetup::paid, true),
            ))
            .components((
                Fieldset::new("Discovery").without_border().column_span_full().schema((
                    // The editors' topics in the reader's language, which the list filters by.
                    topics().input("topics").label(Newsroom::MeetupsTopics),
                    // The announcements' hashtags: one word each, split as they're typed.
                    TagsInput::new(Meetup::hashtags)
                        .label(Newsroom::MeetupsHashtags)
                        .suggestions(["rust", "laravel", "react", "postgres", "ai"])
                        .tag_prefix("#")
                        .split_keys([SplitKey::Space, SplitKey::Comma])
                        .color(Color::Info)
                        .max_items(6)
                        .tag_rules([Rule::alpha_dash(), Rule::max_length(30)]),
                    TagsInput::separated(Meetup::keywords, ",")
                        .label(Newsroom::MeetupsKeywords)
                        .helper_text(Newsroom::MeetupsKeywordsHelp),
                )),
                Select::new(Meetup::languages)
                    .label(Newsroom::MeetupsLanguages)
                    .options(LANGUAGES)
                    .multiple()
                    .searchable()
                    .min_items(1)
                    .max_items(3)
                    // The first language is the one the meetup is held in.
                    .reorderable()
                    .default(["vi"]),
                CheckboxList::new(Meetup::audiences)
                    .label(Newsroom::MeetupsAudiences)
                    .enum_options()
                    .descriptions(Audience::descriptions())
                    .columns(2)
                    .bulk_toggleable(),
                // The website shows the blurb, so its images keep their public URLs, and it links the chapter's
                // calendar feed for subscribers' calendar apps.
                RichEditor::new(Meetup::description)
                    .label(Newsroom::MeetupsDescription)
                    .toolbar_buttons(&[
                        &[RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                        &[RichEditorTool::BulletList],
                        &[RichEditorTool::AttachFiles],
                    ])
                    .link_protocols(["webcal"])
                    .file_attachments_disk("public")
                    .file_attachments_directory("meetups")
                    .file_attachments_visibility(FileVisibility::Public)
                    .column_span_full(),
                // The event page offers each deck under the name its speaker gave it.
                FileUpload::new(Meetup::slides)
                    .label(Newsroom::MeetupsSlides)
                    .disk("public")
                    .directory("slides")
                    .accepted_file_types(["application/pdf"])
                    .max_size(20_480)
                    .store_file_names_in(Meetup::slide_names)
                    .downloadable()
                    .helper_text(Newsroom::MeetupsSlidesHelp)
                    .column_span_full(),
                Hidden::new(Meetup::slide_names),
                // The night's photos, which the event page shows after the meetup, in the organiser's order.
                MediaUpload::related("photos", meetup_photos())
                    .label(Newsroom::MeetupsPhotos)
                    .column_span_full(),
                // Guest speakers have no account; a keynote speaker leaves an email. No two speakers
                // share a GitHub account, and the event page shows each one's headshot. The organisers
                // drag the speakers into the order they take the stage, which their numbers show, and copy a
                // keynote speaker's email to write to them about the night.
                Repeater::new(Meetup::speakers)
                    .schema(|speaker: Form<Speaker>| {
                        speaker.columns(2).components((
                            TextInput::new(Speaker::name)
                                .label(Newsroom::MeetupsSpeakerName)
                                .required()
                                .max_length(100),
                            TextInput::new(Speaker::topic)
                                .label(Newsroom::MeetupsSpeakerTopic)
                                .required()
                                .max_length(255),
                            TextInput::new(Speaker::minutes)
                                .label(Newsroom::MeetupsMinutes)
                                .required()
                                .min_value(5)
                                .max_value(120),
                            TextInput::new(Speaker::github)
                                .label("GitHub")
                                .validation_attribute(Newsroom::MeetupsGithubAccount)
                                .alpha_dash()
                                .max_length(39)
                                .prefix("github.com/")
                                .distinct(),
                            Toggle::new(Speaker::keynote).label(Newsroom::MeetupsKeynote),
                            TextInput::new(Speaker::email)
                                .email()
                                .required_if_accepted(Speaker::keynote),
                            FileUpload::new(Speaker::headshot)
                                .label(Newsroom::MeetupsHeadshot)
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
                        .label(Newsroom::MeetupsCopyEmail)
                        .icon(Icon::Mail)])
                    .add_action_label(Newsroom::MeetupsAddSpeaker)
                    .max_items(8)
                    .cloneable()
                    .collapsible()
                    .column_span_full(),
                // The agenda's slots are records of their own, which the meetup's save writes in order. A
                // slot is three short values, so the agenda reads as a running order: one tight row each.
                Repeater::has_many(Meetup::agenda_items)
                    .schema(|slot: Form<AgendaItem>| {
                        slot.components((
                            TextInput::new(AgendaItem::title)
                                .label(Newsroom::MeetupsTitle)
                                .required()
                                .max_length(255),
                            TimePicker::new(AgendaItem::starts_at)
                                .label(Newsroom::MeetupsStartsAt)
                                .required()
                                .minutes_step(5),
                            TextInput::new(AgendaItem::minutes)
                                .label(Newsroom::MeetupsMinutes)
                                .min_value(5)
                                .max_value(240),
                        ))
                    })
                    .table([
                        form::TableColumn::new(Newsroom::MeetupsTitle).mark_as_required(),
                        form::TableColumn::new(Newsroom::MeetupsStartsAt)
                            .mark_as_required()
                            .width("10rem"),
                        form::TableColumn::new(Newsroom::MeetupsMinutes).width("8rem"),
                    ])
                    .compact()
                    .label(Newsroom::MeetupsAgenda)
                    .item_label(AgendaItem::title)
                    .add_action_label(Newsroom::MeetupsAddSlot)
                    .order_column(AgendaItem::position)
                    .max_items(12)
                    .cloneable()
                    .column_span_full(),
            ))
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
            TextEntry::new(Meetup::kind)
                .label(Newsroom::MeetupsKind)
                .badge()
                .labels(MeetupKind::options())
                .colors(MeetupKind::colors()),
            TextEntry::new(Meetup::level)
                .label(Newsroom::MeetupsLevel)
                .labels(Level::options()),
            TextEntry::new(Meetup::starts_at)
                .label(Newsroom::MeetupsStarts)
                .date_time()
                .date_style(DateStyle::Long)
                .timezone(TIMEZONE),
            TextEntry::new(Meetup::ends_at)
                .label(Newsroom::MeetupsEnds)
                .time()
                .timezone(TIMEZONE)
                .placeholder(Newsroom::MeetupsOpenEnd),
            TextEntry::relationship(Meetup::venue, Venue::name)
                .label(Newsroom::Venue)
                .icon(Icon::MapPin)
                .placeholder(Newsroom::MeetupsOnlineOnly),
            IconEntry::new(Meetup::online)
                .label(Newsroom::MeetupOnline)
                .boolean()
                .labels([
                    (true, Newsroom::MeetupsStreamed),
                    (false, Newsroom::MeetupsInTheRoomOnly),
                ]),
            topics()
                .entry("topic_names")
                .label(Newsroom::MeetupsTopics)
                .placeholder(Newsroom::MeetupsNoTopics),
            TextEntry::new(Meetup::hashtags)
                .label(Newsroom::MeetupsHashtags)
                .badge()
                .placeholder(Newsroom::MeetupsNoHashtags),
            TextEntry::new(Meetup::keywords)
                .label(Newsroom::MeetupsKeywords)
                .separator(",")
                .badge()
                .color(Color::Gray)
                .placeholder(Newsroom::MeetupsNoKeywords),
            MediaThumbnails::entry("photos")
                .label(Newsroom::MeetupsPhotos)
                .column_span_full(),
            RepeatableEntry::new(Meetup::speakers)
                .label(Newsroom::MeetupsSpeakers)
                .placeholder(Newsroom::MeetupsNoSpeakers)
                .schema((
                    TextEntry::new(Speaker::name)
                        .label(Newsroom::MeetupsSpeakerName)
                        .weight(FontWeight::Medium),
                    TextEntry::new(Speaker::topic).label(Newsroom::MeetupsSpeakerTopic),
                    TextEntry::new(Speaker::minutes)
                        .label(Newsroom::MeetupsMinutes)
                        .suffix(Newsroom::MeetupsMinutesSuffix),
                    IconEntry::new(Speaker::keynote)
                        .label(Newsroom::MeetupsKeynote)
                        .boolean()
                        .labels([(true, Newsroom::MeetupsKeynote), (false, Newsroom::MeetupsTalk)])
                        .icon_only(),
                ))
                .table([
                    TableColumn::new(Newsroom::MeetupsSpeaker),
                    TableColumn::new(Newsroom::MeetupsSpeakerTopic),
                    TableColumn::new(Newsroom::MeetupsSlot)
                        .alignment(Alignment::End)
                        .width("6rem"),
                    TableColumn::new(Newsroom::MeetupsKeynote)
                        .hidden_header_label()
                        .alignment(Alignment::Center)
                        .width("4rem"),
                ])
                .column_span_full(),
        ))
    }

    /// The organisers' plan of the coming meetups. A meetup called off shows its date in red, with
    /// the reason on hover; the room's capacity turns amber once sponsors hold half of it, and red
    /// once they hold all of it, with how many seats they hold under it; and the audiences show as
    /// icons, the topics as badges in the reader's language, the hashtags as bullet points that open
    /// to the whole list, and the event page's keywords as badges. The list filters by topic.
    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((
                // The night's first photos beside its title, as the event page leads with them.
                MediaThumbnails::column("thumbnails", thumbnails())
                    .label(Newsroom::MeetupsPhotos)
                    .toggleable(),
                TextColumn::new(Meetup::title)
                    .label(Newsroom::MeetupsTitle)
                    .sortable()
                    .searchable(),
                TextColumn::new(Meetup::kind)
                    .label(Newsroom::MeetupsKind)
                    .badge()
                    .labels(MeetupKind::options())
                    .colors([
                        (MeetupKind::Workshop, Color::Warning),
                        (MeetupKind::Social, Color::Success),
                    ])
                    .color(Color::Info),
                TextColumn::relationship(Meetup::venue, Venue::name)
                    .label(Newsroom::Venue)
                    .icon(Icon::MapPin)
                    .sortable()
                    .searchable(),
                // An organiser checks a streamed meetup's stream from the list, beside the open page.
                IconColumn::new(Meetup::online)
                    .label(Newsroom::MeetupWhere)
                    .true_icon(Icon::Video)
                    .false_icon(Icon::MapPin)
                    .true_color(Color::Info)
                    .false_color(Color::Gray)
                    .labels([
                        (true, Newsroom::MeetupsStreamed),
                        (false, Newsroom::MeetupsInTheRoomOnly),
                    ])
                    .icon_only()
                    .url_with(|meetup: &Meetup| meetup.stream_url.clone().filter(|_| meetup.online))
                    .open_url_in_new_tab()
                    .toggleable_hidden_by_default(),
                TextColumn::new(Meetup::starts_at)
                    .label(Newsroom::MeetupsStartsAt)
                    .date_time()
                    .sortable()
                    .color_with(|meetup: &Meetup| meetup.cancelled_at.map(|_| Color::Danger))
                    .icon_with(|meetup: &Meetup| meetup.cancelled_at.map(|_| Icon::CalendarX))
                    .tooltip_with(|meetup: &Meetup| meetup.cancellation_reason.clone()),
                TextColumn::new(Meetup::ends_at)
                    .label(Newsroom::MeetupsEnds)
                    .time()
                    .toggleable_hidden_by_default(),
                TextColumn::new(Meetup::capacity)
                    .label(Newsroom::MeetupsCapacity)
                    .numeric(0)
                    .placeholder(Newsroom::MeetupsUnlimited)
                    .color_with(|meetup: &Meetup| {
                        let capacity = meetup.capacity?;
                        match meetup.reserved_seats {
                            reserved if reserved >= capacity => Some(Color::Danger),
                            reserved if reserved * 2 >= capacity => Some(Color::Warning),
                            _ => None,
                        }
                    })
                    .description_with(|meetup: &Meetup| {
                        (meetup.capacity.is_some() && meetup.reserved_seats > 0).then(|| {
                            Newsroom::MeetupsReservedForSponsors.message_with(&[("count", &meetup.reserved_seats)])
                        })
                    }),
                TextColumn::new(Meetup::price)
                    .label(Newsroom::MeetupsPrice)
                    .money("VND")
                    .placeholder(Newsroom::MeetupsFree)
                    .toggleable_hidden_by_default(),
                TextColumn::new(Meetup::languages)
                    .label(Newsroom::MeetupsLanguages)
                    .list()
                    .limit_list(2)
                    .toggleable_hidden_by_default(),
                IconColumn::exists(Meetup::agenda_items).label(Newsroom::MeetupsAgenda),
            ))
            .columns((
                IconColumn::list(Meetup::audiences)
                    .label(Newsroom::MeetupsAudiences)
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
                    .label(Newsroom::MeetupsTopics)
                    .toggleable(),
                TextColumn::new(Meetup::hashtags)
                    .label(Newsroom::MeetupsHashtags)
                    .bulleted()
                    .limit_list(2)
                    .expandable_limited_list()
                    .toggleable_hidden_by_default(),
                TextColumn::new(Meetup::keywords)
                    .label(Newsroom::MeetupsKeywords)
                    .separator(",")
                    .badge()
                    .toggleable_hidden_by_default(),
            ))
            .filters((
                // On by default: organisers plan ahead.
                QueryFilter::new("upcoming")
                    .label(Newsroom::MeetupsUpcoming)
                    .toggle()
                    .default()
                    .query_with(|query: Builder<Meetup>, _user: &User| {
                        query.filter(Meetup::starts_at.ge(Timestamp::now()))
                    }),
                // Two nights in one city share its readers, so an organizer looks around a place before booking it.
                QueryFilter::new("near")
                    .label(Newsroom::MeetupsNear)
                    .schema(|form: Form<Near>| {
                        form.components((
                            MapPicker::new(
                                Near::place,
                                MapPickerProps {
                                    center: [21.0285, 105.8542],
                                    zoom: 10,
                                },
                            )
                            .required(),
                            TextInput::new(Near::km)
                                .label(Newsroom::MeetupsWithin)
                                .required()
                                .integer()
                                .min_value(1)
                                .max_value(1000)
                                .suffix("km")
                                .helper_text(Newsroom::MeetupsWithinHelp),
                        ))
                    })
                    .query_with(near)
                    .indicators_with(|near: &Near| {
                        let Location { lat, lng } = near.place;
                        vec![
                            Indicator::new(Newsroom::MeetupsWithinKm.message_with(&[
                                ("km", &near.km),
                                ("lat", &lat),
                                ("lng", &lng),
                            ]))
                            .removable(),
                        ]
                    }),
                topics().filter::<User>("topics").label(Newsroom::MeetupsTopics),
            ))
            // Organisers look up what is on in a city, which the list shows only as the venue's name, and the
            // meetup of a talk on its agenda.
            .searchable(((Meetup::venue, Venue::city), (Meetup::agenda_items, AgendaItem::title)))
            // Those still to come, the soonest first, then the cancelled ones, then those past.
            .default_sort_by([Sort::named("next_occurrence", SortDirection::Asc).query_with(
                |query: Builder<Meetup>, direction: Direction| {
                    query
                        .order_by(expr(Meetup::starts_at.lt(Timestamp::now())).order(direction))
                        .order_by(expr(Meetup::cancelled_at.is_not_null()).order(direction))
                        .order_by(Meetup::starts_at.expr().order(direction))
                },
            )])
    }

    /// Most meetups come back monthly, so an organiser plans the next one from this one: the same
    /// meetup a month later, without this month's slides.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<AddSpeakers>().add::<UploadSlides>().group(
            ActionGroup::new()
                .add::<EditAction>()
                .add_with::<ReplicateAction>(|definition| {
                    definition
                        .label(Newsroom::MeetupsDuplicateNextMonth)
                        .modal_description(Newsroom::MeetupsDuplicateNextMonthDescription)
                        .excluded_attributes((Meetup::slides, Meetup::slide_names, Attribute::related_value("photos")))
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

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<AddSpeakersToSelected>().add::<DeleteBulkAction>()
    }

    /// A meetup's pages: its details, its logistics, and its programme, whose slots are records of
    /// their own under the meetup.
    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.view().edit().resource::<AgendaItemResource>()
    }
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
