//! The hooks of a resource over a record store, which The Forge's Media library has no use for: the actions of its
//! page headers, its widgets, badge, headings and titles, the pages under a record, what runs around the store's writes,
//! what their events carry and where they lead, a registration in the application's own structure, which a plugin's
//! placement in a cluster files there without its group, and a resource in its list's modals, whose edit action may
//! write in place of the store. The store is a help desk's, in memory.

use std::sync::Mutex;

use halogen::action::{Actions, DeleteAction, EditAction, ResourceAction};
use halogen::ai::{AiAccess, Mcp, Scope, Tool};
use halogen::api::{Api, ApiAccess};
use halogen::cluster::ClusterInfo;
use halogen::entries::{Infolist, TextEntry};
use halogen::events::{RecordCreated, RecordDeleted, RecordUpdated};
use halogen::form::{Form, FormData, Operation, TextInput};
use halogen::i18n::Label;
use halogen::macro_support::ResourceCapabilities;
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{assert_panel_boots, assert_write_event};
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget, Widgets};
use halogen::{
    Action, ActionDefinition, ActionResult, Badge, Cluster, Icon, Notification, Panel, Placement, RecordLessPage,
    Resource, ResourceConfiguration, ResourcePage, Row, Status, SubNavigation, any_user, schema,
};
use laravel::auth::Access;
use laravel::event::Event;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub mod support;

use support::access_tokens::AccessTokens;
use support::renderer::Fixture;
use support::{EDITOR, User, WRITER, boot_report};

/// The tag that the help desk keeps before each subject, which no form shows.
const TAG: &str = "[magazine] ";

#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Ticket {
    #[row(key)]
    reference: String,
    subject: String,
    is_closed: bool,
}

#[derive(Default)]
pub struct Desk {
    tickets: Mutex<Vec<Ticket>>,
    /// The hooks that ran, with the store's writes between them.
    log: Mutex<Vec<String>>,
}

impl Desk {
    fn note(&self, line: impl Into<String>) {
        self.log.lock().unwrap().push(line.into());
    }

    fn ticket(&self, reference: &str) -> Option<Ticket> {
        let tickets = self.tickets.lock().unwrap();
        tickets.iter().find(|ticket| ticket.reference == reference).cloned()
    }
}

async fn note(line: impl Into<String>) -> laravel::Result<()> {
    laravel::resolve::<Desk>().await?.note(line);
    Ok(())
}

impl TableSource<User> for Desk {
    type Row = Ticket;

    const SORTABLE: &'static [&'static str] = &["reference"];
    const SEARCHABLE: bool = true;

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Ticket>> {
        let rows = self.tickets.lock().unwrap().clone();
        let total = rows.len() as u64;
        Ok(SourcePage::new(rows).total(total))
    }
}

impl RecordStore<User> for Desk {
    const CAPABILITIES: &'static [Capability] = &[
        Capability::Find,
        Capability::Create,
        Capability::Update,
        Capability::Delete,
    ];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Ticket>> {
        Ok(self.ticket(key))
    }

    async fn create(&self, data: FormData<Ticket>, _user: &User) -> laravel::Result<Ticket> {
        let mut tickets = self.tickets.lock().unwrap();
        let ticket = Ticket {
            reference: format!("T-{}", tickets.len() + 1),
            subject: data.get(Ticket::subject).unwrap_or_default(),
            is_closed: false,
        };
        tickets.push(ticket.clone());
        self.note("created");
        Ok(ticket)
    }

    async fn update(
        &self,
        key: &str,
        _version: Option<&str>,
        data: FormData<Ticket>,
        _user: &User,
    ) -> laravel::Result<Stored<Ticket>> {
        let mut tickets = self.tickets.lock().unwrap();
        let ticket = tickets
            .iter_mut()
            .find(|ticket| ticket.reference == key)
            .ok_or_else(|| laravel::abort(404))?;
        if let Some(subject) = data.get(Ticket::subject) {
            ticket.subject = subject;
        }
        self.note("saved");
        Ok(Stored::Saved(ticket.clone()))
    }

    async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
        self.tickets.lock().unwrap().retain(|ticket| ticket.reference != key);
        self.note("deleted");
        Ok(())
    }
}

pub struct TicketPolicy;

impl TicketPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _ticket: &Ticket) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _ticket: &Ticket) -> bool {
        true
    }

    pub fn delete(_user: &User, _ticket: &Ticket) -> bool {
        true
    }
}

/// Reads the help desk again, from the list's header.
#[derive(Action)]
pub struct Refresh;

impl ResourceAction<TicketResource> for Refresh {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Refresh")
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(Access::from(user.is_editor))
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        note("refreshed").await?;
        Ok(ActionResult::success("The tickets are up to date."))
    }
}

/// How many tickets the list's search leaves, above the list.
#[derive(Widget)]
pub struct Found;

impl Widget for Found {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let search = context.table_query().and_then(|query| query.search.clone());
        let desk = laravel::resolve::<Desk>().await?;
        let tickets = desk.tickets.lock().unwrap();
        let found = tickets
            .iter()
            .filter(|ticket| search.as_ref().is_none_or(|search| ticket.subject.contains(search)))
            .count();
        Ok(StatsOverviewWidget::new([Stat::new("Tickets", found)]))
    }
}

/// The help desk's last reply to the reader.
#[derive(Clone, Serialize, Deserialize, halogen::Input)]
pub struct Reply {
    text: String,
}

/// What the help desk wrote to the reader, on a page of the ticket.
#[halogen::page(resource = TicketResource, slug = "replies", title = "Replies", policy = TicketPolicy::view)]
impl halogen::RecordPage for RepliesPage {
    fn components(form: Form<Reply>) -> Form<Reply> {
        form.components((TextEntry::new(Reply::text),))
    }

    async fn mount(_user: &User, ticket: &Ticket) -> laravel::Result<Reply> {
        Ok(Reply {
            text: format!("We look into {}.", ticket.reference),
        })
    }
}

#[halogen::resource(store = Desk, policy = TicketPolicy, user = User, without_version_check)]
impl halogen::StoreHooks for TicketResource {
    fn form(form: Form<Ticket>) -> Form<Ticket> {
        form.components((TextInput::new(Ticket::subject).required(),))
    }

    fn table(table: Table<Ticket>) -> Table<Ticket> {
        table.columns((
            TextColumn::new(Ticket::reference),
            TextColumn::new(Ticket::subject).searchable(),
        ))
    }

    fn infolist(infolist: Infolist<Ticket>) -> Infolist<Ticket> {
        infolist.components((TextEntry::new(Ticket::subject),))
    }

    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_resource_action::<Refresh>()
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<Found>()
    }

    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.view().page::<RepliesPage>()
    }

    /// The tickets that wait for an answer.
    async fn navigation_badge(_user: &User) -> laravel::Result<Option<Badge>> {
        let desk = laravel::resolve::<Desk>().await?;
        let open = desk
            .tickets
            .lock()
            .unwrap()
            .iter()
            .filter(|ticket| !ticket.is_closed)
            .count();
        Ok((open > 0).then(|| Badge::new(open)))
    }

    async fn page_heading(page: RecordLessPage, _user: &User) -> laravel::Result<schema::PageHeading> {
        Ok(schema::PageHeading {
            heading: (page == RecordLessPage::Index).then(|| "The help desk".to_owned()),
            ..schema::PageHeading::default()
        })
    }

    async fn record_heading(
        operation: Operation,
        ticket: &Ticket,
        _user: &User,
    ) -> laravel::Result<schema::PageHeading> {
        Ok(schema::PageHeading {
            subheading: (operation == Operation::Edit).then(|| format!("Opened as {}", ticket.reference)),
            ..schema::PageHeading::default()
        })
    }

    fn record_title(ticket: &Ticket) -> String {
        format!("Ticket {}", ticket.reference)
    }

    async fn form_locked(ticket: &Ticket, _user: &User) -> Option<String> {
        ticket.is_closed.then(|| "The help desk closed this ticket.".to_owned())
    }

    async fn mutate_before_fill(data: &mut FormData<Ticket>, ticket: &Ticket, _user: &User) -> laravel::Result<()> {
        let subject = ticket.subject.strip_prefix(TAG).unwrap_or(&ticket.subject);
        data.insert(Ticket::subject, subject.to_owned());
        Ok(())
    }

    async fn mutate_before_create(data: &mut FormData<Ticket>, _user: &User) -> laravel::Result<()> {
        tag(data);
        Ok(())
    }

    async fn mutate_before_save(data: &mut FormData<Ticket>, _ticket: &Ticket, _user: &User) -> laravel::Result<()> {
        tag(data);
        Ok(())
    }

    async fn before_create(user: &User) -> laravel::Result<()> {
        if user.is_editor {
            note("before create").await
        } else {
            Err(laravel::abort_with(409, "The help desk is closed to you."))
        }
    }

    async fn after_create(ticket: &Ticket, _user: &User) -> laravel::Result<()> {
        note(format!("after create {}", ticket.reference)).await
    }

    async fn before_save(ticket: &Ticket, _user: &User) -> laravel::Result<()> {
        note(format!("before save {}", ticket.subject)).await
    }

    async fn after_save(ticket: &Ticket, _user: &User) -> laravel::Result<()> {
        note(format!("after save {}", ticket.subject)).await
    }

    async fn before_delete(ticket: &Ticket, _user: &User) -> laravel::Result<()> {
        if ticket.is_closed {
            note("before delete").await
        } else {
            Err(laravel::abort_with(409, "Close the ticket first."))
        }
    }

    async fn after_delete(ticket: &Ticket, _user: &User) -> laravel::Result<()> {
        note(format!("after delete {}", ticket.reference)).await
    }

    fn create_page_redirect(ticket: &Ticket) -> ResourcePage<'_, Ticket> {
        ResourcePage::View(ticket)
    }

    fn edit_page_redirect(_ticket: &Ticket) -> ResourcePage<'_, Ticket> {
        ResourcePage::Index
    }

    fn created_notification(ticket: &Ticket) -> Option<Notification> {
        Some(Notification::new(format!("{} is open.", ticket.reference)).status(Status::Success))
    }

    fn saved_notification(_ticket: &Ticket) -> Option<Notification> {
        None
    }
}

fn tag(data: &mut FormData<Ticket>) {
    if let Some(subject) = data.get(Ticket::subject) {
        data.insert(Ticket::subject, format!("{TAG}{subject}"));
    }
}

/// The application's section for what its readers ask.
struct Support;

impl Cluster for Support {
    const SLUG: &'static str = "support";

    fn title() -> Label {
        "Support".into()
    }
}

/// Where an application files a plugin's tickets.
#[derive(Default)]
pub enum Place {
    #[default]
    OnItsOwn,
    UnderReaders,
    InSupport,
}

impl ResourceConfiguration for Place {
    fn slug(&self) -> Option<&str> {
        matches!(self, Self::UnderReaders).then_some("reader-tickets")
    }

    fn navigation_label(&self) -> Option<Label> {
        matches!(self, Self::UnderReaders).then(|| "Questions".into())
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        matches!(self, Self::InSupport).then(ClusterInfo::of::<Support>)
    }

    fn navigation_group(&self) -> Option<Label> {
        matches!(self, Self::UnderReaders).then(|| "Readers".into())
    }

    fn navigation_icon(&self) -> Option<Icon> {
        matches!(self, Self::UnderReaders).then_some(Icon::CircleCheck)
    }

    fn navigation_sort(&self) -> Option<i32> {
        matches!(self, Self::UnderReaders).then_some(3)
    }

    fn has_create_page(&self) -> bool {
        !matches!(self, Self::UnderReaders)
    }
}

#[halogen::resource(
    store = Desk,
    policy = TicketPolicy,
    user = User,
    slug = "filed-tickets",
    navigation_sort = 7,
    configuration = Place
)]
impl halogen::StoreHooks for FiledTicketResource {
    fn form(form: Form<Ticket>) -> Form<Ticket> {
        form.components((TextInput::new(Ticket::subject),))
    }

    fn table(table: Table<Ticket>) -> Table<Ticket> {
        table.columns((TextColumn::new(Ticket::reference),))
    }

    // Support reads what each ticket is about.
    fn configured_table(table: Table<Ticket>, place: &Place) -> Table<Ticket> {
        match place {
            Place::InSupport => table.columns((TextColumn::new(Ticket::reference), TextColumn::new(Ticket::subject))),
            _ => Self::table(table),
        }
    }
}

/// The tickets that a plugin files where the application's placement says.
#[halogen::resource(store = Desk, policy = TicketPolicy, user = User, slug = "placed-tickets", configuration = Placement)]
impl halogen::StoreHooks for PlacedTicketResource {
    fn form(form: Form<Ticket>) -> Form<Ticket> {
        form.components((TextInput::new(Ticket::subject),))
    }

    fn table(table: Table<Ticket>) -> Table<Ticket> {
        table.columns((TextColumn::new(Ticket::reference),))
    }
}

/// The tickets in the modals of their list.
#[halogen::resource(store = Desk, policy = TicketPolicy, user = User, slug = "quick-tickets", simple, without_view_page)]
impl halogen::StoreHooks for QuickTicketResource {
    fn form(form: Form<Ticket>) -> Form<Ticket> {
        form.components((TextInput::new(Ticket::subject).required(),))
    }

    fn table(table: Table<Ticket>) -> Table<Ticket> {
        table.columns((TextColumn::new(Ticket::reference),))
    }
}

/// The tickets in the modals of their list, whose edit action files a ticket under its new subject itself.
#[halogen::resource(store = Desk, policy = TicketPolicy, user = User, slug = "retitled-tickets", simple, without_view_page)]
impl halogen::StoreHooks for RetitledTicketResource {
    fn form(form: Form<Ticket>) -> Form<Ticket> {
        form.components((TextInput::new(Ticket::subject).required(),))
    }

    fn table(table: Table<Ticket>) -> Table<Ticket> {
        table.columns((TextColumn::new(Ticket::reference),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<EditAction>(EditAction::save_with(retitle))
    }
}

/// Files `ticket` under the subject of `data`, as retitled, in place of the store's update.
async fn retitle(ticket: Ticket, data: FormData<Ticket>, _input: &(), _user: &User) -> laravel::Result<Ticket> {
    let desk = laravel::resolve::<Desk>().await?;
    let subject = format!("{TAG}retitled: {}", data.get(Ticket::subject).unwrap_or_default());
    let mut tickets = desk.tickets.lock().unwrap();
    let filed = tickets
        .iter_mut()
        .find(|filed| filed.reference == ticket.reference)
        .ok_or_else(|| laravel::abort(404))?;
    filed.subject = subject;
    Ok(filed.clone())
}

/// Closes a ticket, which only its row or its pages can.
#[derive(Action)]
pub struct Close;

impl Action for Close {
    type Model = Ticket;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Ticket, ()>) -> ActionDefinition<Ticket, ()> {
        definition.label("Close")
    }

    async fn authorize(_user: &User, _ticket: &Ticket) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_ticket: &mut Ticket, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Closed."))
    }
}

#[halogen::resource(store = Desk, policy = TicketPolicy, user = User)]
impl halogen::StoreHooks for MisplacedTicketResource {
    fn form(form: Form<Ticket>) -> Form<Ticket> {
        form.components((TextInput::new(Ticket::subject),))
    }

    fn table(table: Table<Ticket>) -> Table<Ticket> {
        table.columns((TextColumn::new(Ticket::reference),))
    }

    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Close>()
    }
}

/// The tickets whose edit action takes an extra input, which no store's form has.
#[halogen::resource(store = Desk, policy = TicketPolicy, user = User, slug = "misread-tickets", simple, without_view_page)]
impl halogen::StoreHooks for MisreadTicketResource {
    fn form(form: Form<Ticket>) -> Form<Ticket> {
        form.components((TextInput::new(Ticket::subject).required(),))
    }

    fn table(table: Table<Ticket>) -> Table<Ticket> {
        table.columns((TextColumn::new(Ticket::reference),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<EditAction>(EditAction::save_with(misread))
    }
}

async fn misread(ticket: Ticket, _data: FormData<Ticket>, _input: &String, _user: &User) -> laravel::Result<Ticket> {
    Ok(ticket)
}

/// Opens a closed ticket again, as the reader saw it.
#[derive(Action)]
pub struct Reopen;

impl Action for Reopen {
    type Model = Ticket;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Ticket, ()>) -> ActionDefinition<Ticket, ()> {
        definition.label("Reopen").requires_version()
    }

    async fn authorize(_user: &User, _ticket: &Ticket) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(ticket: &mut Ticket, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        note(format!("reopened {}", ticket.reference)).await?;
        Ok(ActionResult::success("Reopened."))
    }
}

/// What the help desk wrote to the reader of a closed ticket.
#[halogen::page(resource = ClosedTicketResource, slug = "replies", title = "Replies", policy = TicketPolicy::view)]
impl halogen::RecordPage for ClosedRepliesPage {
    fn components(form: Form<Reply>) -> Form<Reply> {
        form.components((TextEntry::new(Reply::text),))
    }

    async fn mount(_user: &User, ticket: &Ticket) -> laravel::Result<Reply> {
        Ok(Reply {
            text: format!("We closed {}.", ticket.reference),
        })
    }
}

/// The closed tickets, which no View page shows and no save compares.
#[halogen::resource(
    store = Desk,
    policy = TicketPolicy,
    user = User,
    slug = "closed-tickets",
    without_create_page,
    without_view_page,
    without_version_check
)]
impl halogen::StoreHooks for ClosedTicketResource {
    fn form(form: Form<Ticket>) -> Form<Ticket> {
        form.components((TextInput::new(Ticket::subject),))
    }

    fn table(table: Table<Ticket>) -> Table<Ticket> {
        table.columns((TextColumn::new(Ticket::reference),))
    }

    fn record_title(ticket: &Ticket) -> String {
        ticket.reference.clone()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Reopen>()
    }

    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.edit().page::<ClosedRepliesPage>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().action::<Reopen>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().action::<Reopen>()
    }
}

/// The tickets in a form that checks the version of each save.
#[halogen::resource(store = Desk, policy = TicketPolicy, user = User, slug = "audited-tickets")]
impl halogen::StoreHooks for AuditedTicketResource {
    fn form(form: Form<Ticket>) -> Form<Ticket> {
        form.components((TextInput::new(Ticket::subject).required(),))
    }

    fn table(table: Table<Ticket>) -> Table<Ticket> {
        table.columns((TextColumn::new(Ticket::reference),))
    }

    async fn mutate_before_fill(data: &mut FormData<Ticket>, ticket: &Ticket, _user: &User) -> laravel::Result<()> {
        let subject = ticket.subject.strip_prefix(TAG).unwrap_or(&ticket.subject);
        data.insert(Ticket::subject, subject.to_owned());
        Ok(())
    }

    async fn mutate_before_save(data: &mut FormData<Ticket>, _ticket: &Ticket, _user: &User) -> laravel::Result<()> {
        tag(data);
        Ok(())
    }
}

fn ticket(reference: &str, subject: &str, is_closed: bool) -> Ticket {
    Ticket {
        reference: reference.to_owned(),
        subject: format!("{TAG}{subject}"),
        is_closed,
    }
}

fn create() -> Application {
    serving(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<TicketResource>()
            .configured_resource(FiledTicketResource::with_configuration(Place::InSupport))
            .resource::<QuickTicketResource>()
            .resource::<RetitledTicketResource>(),
    )
}

fn create_audited() -> Application {
    serving(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<AuditedTicketResource>(),
    )
}

/// The closed tickets, opened to scripts and AI clients.
fn create_closed() -> Application {
    serving(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<ClosedTicketResource>()
            .access_tokens::<AccessTokens>()
            .api(Api::new())
            .mcp(Mcp::new()),
    )
}

fn serving(panel: Panel<User>) -> Application {
    support::configure(panel)
        .with_services(|app| {
            app.instance(Desk {
                tickets: Mutex::new(vec![
                    ticket("T-1", "A missing issue", false),
                    ticket("T-2", "An old address", true),
                ]),
                log: Mutex::default(),
            });
        })
        .with_events(|events, _| {
            events.listen(async |_: Event<RecordCreated>| note("told of the create").await);
            events.listen(async |_: Event<RecordUpdated>| note("told of the save").await);
            events.listen(async |_: Event<RecordDeleted>| note("told of the delete").await);
        })
        .create()
}

async fn log(app: &Application) -> Vec<String> {
    app.resolve::<Desk>().await.log.lock().unwrap().clone()
}

fn subject(subject: &str) -> FormData<Ticket> {
    FormData::new().set(Ticket::subject, subject)
}

#[laravel::test(app = create)]
async fn the_list_has_its_heading_its_titles_its_badge_and_its_header_action(app: Application) {
    let page = app
        .halogen()
        .index::<TicketResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    page.equals("heading.heading", "The help desk")
        .equals("records.data.0.$title", "Ticket T-1")
        .equals("headerActions.0.name", "refresh")
        .has("actionStates.refresh");
    page.reload_only(&["navigationBadges"])
        .await
        .equals("navigationBadges", json!({ "/admin/tickets": { "label": "1" } }));

    let refresh = || {
        app.halogen::<User>()
            .call_resource_action::<TicketResource, Refresh>(())
    };
    refresh().acting_as(&WRITER).await.assert_forbidden();
    refresh()
        .acting_as(&EDITOR)
        .from("/admin/tickets")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The tickets are up to date.");
    assert_eq!(log(&app).await, ["refreshed"]);
}

#[laravel::test(app = create)]
async fn a_widget_above_the_list_reads_the_lists_query(app: Application) {
    for (url, found) in [("/admin/tickets", 2), ("/admin/tickets?search=address", 1)] {
        let page = app.get(url).acting_as(&EDITOR).await.assert_ok().assert_halogen();
        assert_eq!(page.widget_data::<Found>().await.stats[0].value, found, "{url}");
    }
}

#[laravel::test(app = create)]
async fn a_record_has_its_title_and_the_pages_of_its_sub_navigation(app: Application) {
    let view = app
        .halogen()
        .show::<TicketResource>("T-1")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    view.equals("record.$title", "Ticket T-1")
        .equals("subNavigation.1.label", "Replies");
    app.halogen()
        .record_page::<RepliesPage>("T-1")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_see("We look into T-1.");
}

#[laravel::test(app = create_closed)]
async fn the_crumb_of_a_record_without_a_view_page_leads_nowhere(app: Application) {
    app.halogen()
        .record_page::<ClosedRepliesPage>("T-2")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals(
            "breadcrumbs",
            json!([
                { "title": "Tickets", "url": "/admin/closed-tickets" },
                { "title": "T-2" },
                { "title": "Replies" },
            ]),
        );
}

#[laravel::test(app = create_closed)]
async fn an_ai_client_reads_a_stores_resource_in_a_panel_without_tenants(app: Application) {
    let client = app.halogen().mcp(&EDITOR);
    client
        .tools()
        .await
        .assert_listed([Tool::DescribeResources, Tool::ListRecords]);
    client
        .tool(Tool::ListRecords, json!({ "resource": "closed-tickets" }))
        .await
        .assert_ok()
        .assert_structured(json!({ "resource": "closed-tickets" }));
}

#[laravel::test(app = create_closed)]
async fn a_run_sends_no_version_where_the_resource_checks_none(app: Application) {
    app.halogen()
        .mcp(&EDITOR)
        .scopes([Scope::Read, Scope::Actions])
        .tool(
            Tool::RunAction,
            json!({ "resource": "closed-tickets", "action": "reopen", "keys": ["T-2"] }),
        )
        .await
        .assert_ok();
    app.halogen()
        .api(&EDITOR)
        .scopes([Scope::Read, Scope::Actions])
        .action::<Reopen>(json!({ "selection": { "keys": ["T-1"] } }))
        .await
        .assert_ok();
    assert_eq!(log(&app).await, ["reopened T-2", "reopened T-1"]);
}

#[laravel::test(app = create)]
async fn a_create_runs_its_hooks_around_the_store_and_leads_where_the_resource_says(app: Application) {
    let store = || app.halogen().store::<TicketResource>(subject("A late issue"));
    store().acting_as(&WRITER).await.assert_redirect();
    assert!(log(&app).await.is_empty(), "the store created nothing");

    let created = store().acting_as(&EDITOR).await;
    created.assert_redirect_to("/admin/tickets/T-3");
    assert_eq!(
        log(&app).await,
        ["before create", "created", "after create T-3", "told of the create"]
    );
    let desk = app.resolve::<Desk>().await;
    assert_eq!(desk.ticket("T-3"), Some(ticket("T-3", "A late issue", false)));

    store()
        .acting_as(&EDITOR)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "T-4 is open.");
}

#[laravel::test(app = create)]
async fn an_edit_shows_and_saves_what_its_hooks_make_of_the_values(app: Application) {
    app.halogen()
        .edit::<TicketResource>("T-1")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.subject", "A missing issue")
        .equals("heading.subheading", "Opened as T-1")
        .missing("resource.form.locked");

    let save = || {
        app.halogen()
            .update::<TicketResource>("T-1", subject("Two missing issues"))
    };
    save().acting_as(&EDITOR).await.assert_redirect_to("/admin/tickets");
    let tagged = format!("{TAG}Two missing issues");
    assert_eq!(
        log(&app).await,
        [
            format!("before save {TAG}A missing issue"),
            "saved".to_owned(),
            format!("after save {tagged}"),
            "told of the save".to_owned(),
        ]
    );
    save()
        .acting_as(&EDITOR)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_not_notified();
}

#[laravel::test(app = create)]
async fn a_locked_form_is_read_only_and_refuses_a_save(app: Application) {
    app.halogen()
        .edit::<TicketResource>("T-2")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("resource.form.locked", true)
        .equals(
            "resource.form.components.0.heading",
            "The help desk closed this ticket.",
        );
    app.halogen()
        .update::<TicketResource>("T-2", subject("A new address"))
        .acting_as(&EDITOR)
        .from("/admin/tickets/T-2/edit")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The help desk closed this ticket.");
    assert!(log(&app).await.is_empty(), "the store saved nothing");
}

#[laravel::test(app = create)]
async fn a_delete_runs_its_hooks_around_the_store(app: Application) {
    let delete = |reference: &str| {
        app.halogen::<User>()
            .call_action::<TicketResource, DeleteAction>(reference, ())
            .acting_as(&EDITOR)
    };
    delete("T-1").await.assert_redirect();
    assert!(log(&app).await.is_empty(), "the store deleted nothing");
    delete("T-2").await.assert_redirect();
    assert_eq!(
        log(&app).await,
        ["before delete", "deleted", "after delete T-2", "told of the delete"]
    );
}

#[test]
fn a_registration_takes_its_place_in_the_applications_structure() {
    let own = FiledTicketResource::new();
    assert_eq!(own.identity().slug(), "filed-tickets");
    assert!(own.navigation().navigation_group().is_none());
    assert_eq!(own.navigation().navigation_sort(), Some(7));
    assert!(own.authorization().has_create_page());

    let readers = FiledTicketResource::with_configuration(Place::UnderReaders);
    assert_eq!(readers.identity().slug(), "reader-tickets");
    assert_eq!(
        readers.identity().default_registration_slug().as_deref(),
        Some("filed-tickets")
    );
    assert_eq!(readers.navigation().navigation_label(), "Questions");
    let group = readers.navigation().navigation_group();
    assert_eq!(group.map(|group| group.text()).as_deref(), Some("Readers"));
    assert_eq!(readers.navigation().navigation_icon(), Some(Icon::CircleCheck));
    assert_eq!(readers.navigation().navigation_sort(), Some(3));
    assert!(!readers.authorization().has_create_page());

    let support = FiledTicketResource::with_configuration(Place::InSupport);
    assert_eq!(support.identity().slug(), "support/filed-tickets");
    assert!(support.identity().cluster().is_some());
}

#[test]
fn a_placement_in_a_cluster_files_the_registration_there_without_its_group() {
    let placement = || Placement::default().navigation_group("Readers").cluster::<Support>();
    let placed = PlacedTicketResource::with_configuration(placement());
    assert_eq!(placed.identity().slug(), "support/placed-tickets");
    assert!(placed.navigation().navigation_group().is_none());
    assert_panel_boots(
        &Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .configured_resource(PlacedTicketResource::with_configuration(placement())),
    );
}

#[laravel::test(app = create)]
async fn a_registration_in_a_cluster_serves_its_pages_under_the_clusters_path(app: Application) {
    app.get("/admin/support/filed-tickets")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .equals("records.data.0.subject", "[magazine] A missing issue");
    let delete = app
        .post("/admin/support/filed-tickets/T-2/actions/delete")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await;
    delete.assert_redirect_to("/admin/support/filed-tickets");
}

#[laravel::test(app = create)]
async fn a_simple_resource_writes_in_its_lists_modals(app: Application) {
    let create_url = QuickTicketResource::url(ResourcePage::Create);
    assert!(create_url.is_ok_and(|url| url.ends_with("/admin/quick-tickets?create=1")));
    for page in ["create", "T-1/edit"] {
        app.get(format!("/admin/quick-tickets/{page}"))
            .acting_as(&EDITOR)
            .await
            .assert_not_found();
    }
    app.get("/admin/quick-tickets")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("simple", true);
    app.halogen()
        .update::<QuickTicketResource>("T-1", subject("Found it"))
        .acting_as(&EDITOR)
        .from("/admin/quick-tickets")
        .await
        .assert_redirect_to("/admin/quick-tickets");
    let desk = app.resolve::<Desk>().await;
    assert_eq!(
        desk.ticket("T-1").map(|ticket| ticket.subject).as_deref(),
        Some("Found it")
    );
}

#[laravel::test(app = create)]
async fn a_simple_resources_edit_action_writes_in_place_of_the_store(app: Application) {
    app.halogen()
        .update::<RetitledTicketResource>("T-1", subject("Found it"))
        .acting_as(&EDITOR)
        .from("/admin/retitled-tickets")
        .await
        .assert_redirect_to("/admin/retitled-tickets");
    let desk = app.resolve::<Desk>().await;
    assert_eq!(
        desk.ticket("T-1").map(|ticket| ticket.subject).as_deref(),
        Some("[magazine] retitled: Found it")
    );
    assert!(
        !log(&app).await.contains(&"saved".to_owned()),
        "the store's update didn't run"
    );
}

#[laravel::test(app = create)]
async fn a_stores_write_event_carries_the_fields_of_its_form(app: Application) {
    let events = laravel::event::fake();
    app.halogen()
        .store::<QuickTicketResource>(subject("A new issue"))
        .acting_as(&EDITOR)
        .from("/admin/quick-tickets")
        .await
        .assert_redirect_to("/admin/quick-tickets");
    // The store also gave the ticket its reference and left it open, which no field of the form writes.
    assert_write_event::<RecordCreated>(&events, |event| {
        let subject = event.change("subject");
        event.resource == "quick-tickets"
            && event.changes.len() == 1
            && subject.is_some_and(|change| change.old.is_null() && change.new == "A new issue")
    });
}

#[test]
fn a_record_action_in_the_lists_header_fails_the_boot_naming_both() {
    let panel = || Panel::new(any_user::<User>).renderer::<Fixture>();
    let report = boot_report(&panel().resource::<MisplacedTicketResource>());
    assert!(
        report.contains(
            "MisplacedTicketResource's `index_header_actions` shows `close`, which runs on a record, and the page has \
             none"
        ),
        "{report}"
    );
    assert_panel_boots(&panel().resource::<TicketResource>());
}

#[laravel::test(app = create_audited)]
async fn a_conflict_holds_the_values_as_the_edit_page_shows_them(app: Application) -> laravel::Result<()> {
    let save = async |subject: &Value, version: &str| {
        app.halogen()
            .versions([("T-1", version)])
            .update_raw::<AuditedTicketResource>("T-1", json!({ "subject": subject }))
            .acting_as(&EDITOR)
            .from("/admin/audited-tickets/T-1/edit")
            .follow_redirects()
            .await
            .assert_halogen()
    };
    let conflict = save(&json!("Mine"), "stale").await;
    let flash = serde_json::to_value(&conflict.page().flash)?;
    let theirs = &flash["conflict"]["theirs"];
    assert_eq!(theirs["subject"], "A missing issue");

    // The form takes their value for a field that the user didn't change, and sends it back.
    let version = flash["conflict"]["version"].as_str().expect("the ticket's version");
    save(&theirs["subject"], version).await;
    let kept = app.resolve::<Desk>().await.ticket("T-1").expect("the ticket");
    assert_eq!(kept.subject, format!("{TAG}A missing issue"));
    Ok(())
}

#[test]
fn a_panel_refuses_a_store_whose_edit_action_takes_an_extra_input() {
    let panel = Panel::new(any_user::<User>).renderer::<Fixture>();
    let report = boot_report(&panel.resource::<MisreadTicketResource>());
    assert!(
        report.contains(
            "MisreadTicketResource's `EditAction::save_with` takes a `&alloc::string::String`, but a store's form has no \
             extra input: take a `&()`"
        ),
        "{report}"
    );
}
