use halogen::action::{Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction};
use halogen::ai::AiAccess;
use halogen::entries::{Infolist, TextEntry};
use halogen::export::{Csv, ExportAction, ExportBulkAction, ExportColumn, Xlsx};
use halogen::form::{CheckboxList, Form, Hidden, Operation, Radio, Select, TextInput, Toggle, field};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{
    DateConstraint, DateFilter, FiltersLayout, FiltersSection, QueryBuilder, SearchMode, SelectConstraint,
    SelectFilter, Table, TernaryFilter, TextColumn, TextConstraint,
};
use halogen::widgets::{WidgetPage, Widgets};
use halogen::{Color, HasOptions, Icon, Notification, ResourcePage, Status};
use laravel::mail::{self, Message};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::admin::actions::{EmailSelectedSubscribers, RemindPendingReaders, UnsubscribeSelected};
use crate::admin::navigation::Desk;
use crate::admin::newsroom::Newsroom;
use crate::admin::widgets::{AudienceGrowth, SubscribersByStatus};
use crate::http::handlers::subscriptions;
use crate::models::{EDITIONS, Publication, Records, Subscriber, SubscriberPolicy, SubscriberStatus, User};

/// The languages the newsletter is written in, named from the staff's catalog.
const LOCALES: [(&str, Records); 2] = [("en", Records::English), ("vi", Records::Vietnamese)];

/// Where readers subscribe from: the website's form, the panel, and the imported sign-up sheets, named from the staff's
/// catalog.
const SOURCES: [(&str, Records); 3] = [
    ("website", Records::Website),
    ("panel", Records::Panel),
    ("import", Records::Import),
];

/// What the create form asks besides the reader's columns.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct SubscriberInput {
    /// Whether a reader whom the team adds gets the email that confirms their address. A reader who
    /// already confirmed by phone or at a meetup doesn't need it.
    #[serde(default)]
    pub send_confirmation: bool,
}

/// What the team chooses as it exports the list.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct SubscriberExportOptions {
    /// Whether the file hides the readers' addresses, as a sponsor's report does. The mailing service
    /// needs them.
    #[serde(default)]
    pub mask_addresses: bool,
}

/// What the team chooses as it imports a sign-up sheet.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct SubscriberImportOptions {
    /// Whether each new reader gets the email that confirms their address.
    #[serde(default)]
    pub send_confirmation: bool,
}

/// The email with the link that confirms a pending reader's address, as the website sends it.
pub fn confirmation_email(subscriber: &Subscriber) -> laravel::Result<Message> {
    let link = laravel::url::signed_route(subscriptions::confirm, subscriber.id)?;
    Ok(Message::new()
        .subject("Confirm your subscription to The Forge")
        .text(format!(
            "Hi {},\n\nPlease confirm that you want The Forge's newsletter at this address:\n\n{link}\n\n\
             If you didn't sign up for it, ignore this email and you won't get the newsletter.",
            subscriber.first_name
        )))
}

/// The newsletter's readers, whom the community team looks up for support. Its writes skip the
/// panel's transaction: `after_create` mails the double opt-in, which must not wait on one.
#[halogen::resource(
    model = Subscriber,
    policy = SubscriberPolicy,
    model_label = Newsroom::SubscribersModel,
    plural_model_label = Newsroom::SubscribersPlural,
    navigation_label = Newsroom::SubscribersNavigation,
    tenant = Publication,
    tenant_ownership_relationship = Subscriber::publication_id,
    input = SubscriberInput,
    database_transactions = false,
    navigation_icon = Icon::Mail,
    navigation_group = Desk::Audience,
    navigation_sort = 1,
    record_title_attribute = Subscriber::email,
    globally_searchable_attributes = [Subscriber::email, Subscriber::first_name, Subscriber::last_name]
)]
impl halogen::ResourceHooks for SubscriberResource {
    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.columns(2).components((
            // Addresses are stored lowercased, so that a reader can't subscribe twice in two cases. The
            // field trims them, as every text field does.
            TextInput::new(Subscriber::email)
                .label(Newsroom::SubscribersEmail)
                .email()
                .required()
                .max_length(255)
                .unique()
                .placeholder("reader@example.com")
                .suffix_icon(Icon::Mail)
                .dehydrate_state_with(|email| match email {
                    Value::String(email) => Value::String(email.to_lowercase()),
                    other => other,
                })
                .column_span_full(),
            TextInput::new(Subscriber::first_name)
                .label(Newsroom::SubscribersFirstName)
                .required()
                .max_length(100),
            TextInput::new(Subscriber::last_name)
                .label(Newsroom::SubscribersLastName)
                .max_length(100),
            Select::new(Subscriber::status)
                .label(Newsroom::SubscribersStatus)
                .enum_options()
                .required()
                .default(SubscriberStatus::Pending),
            Radio::new(Subscriber::locale)
                .label(Newsroom::SubscribersLanguage)
                .options(LOCALES)
                .default("en")
                .inline(),
            CheckboxList::new(Subscriber::interests)
                .label(Newsroom::SubscribersEditions)
                .options(EDITIONS)
                .columns(2)
                .column_span_full(),
            Hidden::new(Subscriber::source).default("panel"),
            Toggle::new(SubscriberInput::send_confirmation)
                .label(Newsroom::SubscribersSendConfirmation)
                .helper_text(Newsroom::SubscribersSendConfirmationHelp)
                .default(true)
                .visible_on(Operation::Create)
                .visible_when(field(Subscriber::status).eq("pending"))
                .column_span_full(),
        ))
    }

    /// Mails a pending reader whom the team adds the link that confirms their address, as the
    /// website does, unless the team turned the email off, and tells the team beside the create's own
    /// toast.
    async fn after_create(subscriber: &Subscriber, input: &SubscriberInput, _user: &User) -> laravel::Result<()> {
        if subscriber.status != SubscriberStatus::Pending || !input.send_confirmation {
            return Ok(());
        }
        mail::to(&subscriber.email)
            .queue(confirmation_email(subscriber)?)
            .await?;
        Notification::new(Newsroom::SubscribersConfirmationSent)
            .markdown_body(&format!("The link in it confirms **{}**.", subscriber.email))
            .status(Status::Info)
            .color(Color::Info)
            .send()
    }

    /// The team adds readers one after another from support requests, so a create returns to the list.
    fn create_page_redirect(_subscriber: &Subscriber) -> ResourcePage<'_, i64> {
        ResourcePage::Index
    }

    fn infolist(infolist: Infolist<Subscriber>) -> Infolist<Subscriber> {
        infolist.components((
            TextEntry::new(Subscriber::email)
                .label(Newsroom::SubscribersEmail)
                .icon(Icon::Mail)
                .inline_label()
                .copyable(),
            TextEntry::new(Subscriber::status)
                .label(Newsroom::SubscribersStatus)
                .badge()
                .labels(SubscriberStatus::options())
                .colors(status_colors()),
            TextEntry::computed("editions", |subscriber: &Subscriber| {
                subscriber
                    .interests
                    .0
                    .iter()
                    .map(|key| edition(key).to_owned())
                    .collect::<Vec<_>>()
            })
            .list()
            .bulleted()
            .placeholder(Newsroom::SubscribersNoEdition),
            TextEntry::new(Subscriber::source)
                .label(Newsroom::SubscribersSubscribedFrom)
                .labels(SOURCES),
            TextEntry::new(Subscriber::confirmed_at)
                .label(Newsroom::SubscribersConfirmed)
                .since()
                .date_time_tooltip()
                .placeholder(Newsroom::SubscribersNotYet),
        ))
    }

    /// A long list, which counts up to 10,000 readers, with the confirmed readers who get the
    /// newsletter first. Name sorts by the first name and the address, which every reader has,
    /// rather than the last name, which some lack. Staff search it by part of a reader's email
    /// address or name, which the browser doesn't keep once they leave the list. Its rows are
    /// striped, which keeps the eye on one reader across the row.
    ///
    /// The filters sit in a sidebar beside the list, which the team collapses to read wide rows. A
    /// sponsor's report or a cleanup starts from a segment that the query builder puts together, such
    /// as the readers who subscribed from an import last year and never confirmed. The team sets
    /// several filters before looking at the list, so the list waits for Apply. The status and the
    /// segment always show, and the others as the team adds them.
    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table
            .columns((
                // A bounced address or a reader who wrote in is looked up by the address alone, and by
                // name apart from it.
                TextColumn::new(Subscriber::email)
                    .label(Newsroom::SubscribersEmail)
                    .sortable()
                    .searchable_individually(),
                TextColumn::computed("name", |subscriber: &Subscriber| match &subscriber.last_name {
                    Some(last_name) => format!("{} {last_name}", subscriber.first_name),
                    None => subscriber.first_name.clone(),
                })
                .label(Newsroom::SubscribersName)
                .sortable_by([Subscriber::first_name, Subscriber::email])
                .searchable_by([Subscriber::first_name])
                .searchable_by([Subscriber::last_name])
                .searchable_individually(),
                TextColumn::new(Subscriber::status)
                    .label(Newsroom::SubscribersStatus)
                    .badge()
                    .labels(SubscriberStatus::options())
                    .colors(status_colors()),
                TextColumn::new(Subscriber::created_at)
                    .label(Newsroom::SubscribersSubscribed)
                    .date()
                    .sortable(),
            ))
            .filters((
                SelectFilter::new(Subscriber::status)
                    .label(Newsroom::SubscribersStatus)
                    .options(SubscriberStatus::options())
                    .default(SubscriberStatus::Subscribed)
                    .always_visible(),
                TernaryFilter::new(Subscriber::confirmed_at)
                    .label(Newsroom::SubscribersConfirmed)
                    .default(true),
                DateFilter::new(Subscriber::created_at).label(Newsroom::SubscribersSubscribed),
                // The section heads the segment; the builder under it names what it holds.
                QueryBuilder::new()
                    .label(Newsroom::SubscribersRules)
                    .always_visible()
                    .constraints((
                        TextConstraint::new(Subscriber::email).label(Newsroom::SubscribersEmail),
                        TextConstraint::new(Subscriber::first_name).label(Newsroom::SubscribersFirstName),
                        TextConstraint::new(Subscriber::last_name).label(Newsroom::SubscribersLastName),
                        SelectConstraint::new(Subscriber::status)
                            .label(Newsroom::SubscribersStatus)
                            .options(SubscriberStatus::options()),
                        SelectConstraint::new(Subscriber::locale)
                            .label(Newsroom::SubscribersLanguage)
                            .options(LOCALES),
                        SelectConstraint::new(Subscriber::source)
                            .label(Newsroom::SubscribersSubscribedFrom)
                            .options(SOURCES),
                        DateConstraint::new(Subscriber::created_at).label(Newsroom::SubscribersSubscribed),
                        DateConstraint::new(Subscriber::confirmed_at).label(Newsroom::SubscribersConfirmed),
                    )),
            ))
            .filters_layout(FiltersLayout::BeforeContentCollapsible)
            .defer_filters()
            .filters_form_schema((
                FiltersSection::new(Newsroom::SubscribersSubscription).filters([
                    "status",
                    "confirmed_at",
                    "created_at",
                ]),
                FiltersSection::new(Newsroom::SubscribersSegment)
                    .description(Newsroom::SubscribersSegmentHelp)
                    .collapsible()
                    .filters(["builder"]),
            ))
            .striped()
            // A part of an address or a name finds a reader among a million through a trigram index.
            .search_mode(SearchMode::Trigram)
            // The team searches and filters the list rather than reading it to its end, so the list
            // counts its first 10,000 readers and no more, and a search narrows it to an exact count.
            .count_limit(10_000)
            .extreme_pagination_links()
            .paginated([25, 50, 100])
            .default_pagination_page_option(50)
            // Counting and filtering a million readers takes a moment, so the list paints its frame first
            // and its readers arrive right after.
            .lazy_loaded()
            // A search names a reader by their email, which neither the browser nor a saved view keeps.
            .without_query_persistence()
            .without_saved_views()
    }

    /// The mailing list as a workbook, for the newsletter's mailing service and its sponsors' reports,
    /// or as a CSV file. A workbook can't stream, so the list opens again and the file arrives as a
    /// notification. A sponsor's report shows who reads the edition, and not how to write to them.
    fn export(action: ExportAction<Subscriber>) -> ExportAction<Subscriber> {
        action
            .formats((Xlsx, Csv))
            .columns((ExportColumn::new(Subscriber::email)
                .label(Newsroom::SubscribersEmail)
                .state_with_options(|subscriber: &Subscriber, options: &SubscriberExportOptions| {
                    if options.mask_addresses {
                        masked(&subscriber.email)
                    } else {
                        subscriber.email.clone()
                    }
                }),))
            .options::<SubscriberExportOptions>((Toggle::new(SubscriberExportOptions::mask_addresses)
                .label(Newsroom::SubscribersMask)
                .helper_text(Newsroom::SubscribersMaskHelp),))
    }

    /// The sign-up sheets of the meetups, which the organizers keep in Excel, and the lists of partner
    /// newsletters. A reader already on the list keeps their address and gets their name and editions
    /// updated, and a sheet without their last name keeps the one on the list; a new one starts the
    /// double opt-in, and gets its email when the team asks for it, as a partner's list may have
    /// confirmed its readers already. A sheet's English headers map in every language of the panel.
    fn import(action: ImportAction<Subscriber>) -> ImportAction<Subscriber> {
        action
            .columns([
                ImportColumn::new(Subscriber::email)
                    .label(Newsroom::SubscribersEmail)
                    .required_mapping()
                    .guess(["E-mail", "Email address"])
                    .example("ann@example.com"),
                ImportColumn::new(Subscriber::first_name)
                    .label(Newsroom::SubscribersFirstName)
                    .required_mapping()
                    .guess(["First name"])
                    .example("Ann"),
                ImportColumn::new(Subscriber::last_name)
                    .label(Newsroom::SubscribersLastName)
                    .ignore_blank_state()
                    .guess(["Last name"])
                    .example("Lee"),
                ImportColumn::new(Subscriber::interests)
                    .label(Newsroom::SubscribersEditions)
                    .guess(["Editions"])
                    .example("weekly, events"),
                ImportColumn::new(Subscriber::locale)
                    .label(Newsroom::SubscribersLanguage)
                    .guess(["Language"])
                    .example("en"),
            ])
            .resolve_record(Subscriber::email)
            .fill_on_create(Subscriber::source, "import")
            .fill_on_create(Subscriber::status, SubscriberStatus::Pending)
            .fill_on_create_with(
                SubscriberInput::send_confirmation,
                |options: &SubscriberImportOptions| options.send_confirmation,
            )
            .options::<SubscriberImportOptions>((Toggle::new(SubscriberImportOptions::send_confirmation)
                .label(Newsroom::SubscribersSendTheConfirmation)
                .helper_text(Newsroom::SubscribersSendTheConfirmationHelp),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DeleteAction>()
    }

    /// The team reminds the readers who never confirmed their address, beside the sign-up sheets'
    /// import.
    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_resource_action::<RemindPendingReaders>().add_import()
    }

    /// A sponsor's report holds the readers who opted into its edition, which the team selects and
    /// exports.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
            .add::<ExportBulkAction>()
            .add::<UnsubscribeSelected>()
            .add_collection::<EmailSelectedSubscribers>()
            .add::<DeleteBulkAction>()
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<AudienceGrowth>(|widget| widget.on(WidgetPage::Index))
            .add_with::<SubscribersByStatus>(|widget| widget.on(WidgetPage::Index))
    }

    /// Readers' personal data stays out of AI clients, whoever connects them.
    fn ai() -> AiAccess<Self> {
        AiAccess::none()
    }
}

/// `email` with the first letter of its name alone, such as `m•••@example.com`.
fn masked(email: &str) -> String {
    let (name, domain) = email.split_once('@').unwrap_or((email, ""));
    format!("{}•••@{domain}", name.chars().next().unwrap_or_default())
}

fn status_colors() -> [(SubscriberStatus, Color); 3] {
    [
        (SubscriberStatus::Pending, Color::Warning),
        (SubscriberStatus::Subscribed, Color::Success),
        (SubscriberStatus::Bounced, Color::Danger),
    ]
}

/// The name of the edition `key`, or the key of one the newsletter no longer has.
fn edition(key: &str) -> &str {
    EDITIONS
        .iter()
        .find(|(edition, _)| *edition == key)
        .map_or(key, |(_, name)| name)
}
