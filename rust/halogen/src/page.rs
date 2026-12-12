//! Schema pages: the [`Page`] trait, which `#[halogen::page]` implements, the [`PanelPage`] that it
//! shares with a custom page, and the registered pages that the panel routes to.

use std::any::{Any, TypeId};
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::Access;
use laravel::http::Response;
use laravel::inertia;
use laravel::pagination::Paginator;
use laravel::routing::Router;
use serde_json::{Map, Value, json};

use crate::action::{ActionResult, Input, PageActions, form_action};
use crate::cluster::ClusterInfo;
use crate::form::state::{after_validation_problem, live_fields_problem};
use crate::form::{
    FileRules, Form, FormInput, ItemKeys, Operation, StoredFiles, UploadTarget, item_form_fields, store_files,
    upload_rules,
};
use crate::http::PanelUser;
use crate::http::handlers::field_options::{form_options, related_models, related_resources};
use crate::http::handlers::{form_action_runs, form_states, page_action_runs, pages};
use crate::http::precognition::{self, HandlePrecognitiveRequests, Precognition};
use crate::i18n::Label;
use crate::navigation::{Badge, NavigationParent};
use crate::options::HasLabel;
use crate::panel::AnyPanel;
use crate::relation_manager::{ManagesRelation, OwnedBy, Owner, RelationManager, scoped_query};
use crate::resource::{BoxFuture, Labels, TableQuery, key_segment};
use crate::schema::{self, Icon, SelectOption, Version, Width};
use crate::table::{Row, SourceQuery, Table, TableSource, source_problems};
use crate::widgets::{TableDefaults, TableWidget, WidgetConfiguration, Widgets, can_list, table_page};
use crate::{Admin, ModelResource, PanelId, RecordAbility, Resource};

/// A schema page: a page of the panel besides the resources', such as its settings, built from the
/// same fields, entries and layouts as a resource's form, which needs no Node in the host.
///
/// `#[halogen::page]` implements [`Page`] for an `impl` block:
///
/// ```ignore
/// #[derive(halogen::Input, Serialize, Deserialize)]
/// pub struct Profile {
///     pub name: String,
///     pub email: String,
/// }
///
/// #[halogen::page(slug = "profile", policy = AdminPolicy::view_panel, navigation_icon = Icon::UserCog)]
/// impl ProfilePage {
///     fn components(form: Form<Profile>) -> Form<Profile> {
///         form.components((TextInput::new(Profile::name).required(), TextEntry::new(Profile::email)))
///     }
///
///     async fn mount(user: &User) -> laravel::Result<Profile> {
///         Ok(Profile { name: user.name.clone(), email: user.email.clone() })
///     }
///
///     async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
///         user.clone().update().name(profile.name).await?;
///         Ok(ActionResult::none())
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).page::<ProfilePage>()
/// ```
///
/// The page lives at `{panel}/{slug}`, renders as `Halogen/Pages/Show` inside the panel's layout and
/// has an item in the sidebar. Its form is typed by its data, a struct that derives
/// [`Input`](crate::Input): `mount` fills it, and `submit` receives it validated by the fields' rules.
/// A page without `mount` starts from its fields' defaults, and one without `submit` shows its form
/// read-only, as does one whose `authorize_submit` denies the user, under the denial's message. A
/// singular resource, such as the user's own profile or an application's settings, is a page whose
/// `mount` reads the record and whose `submit` writes it.
///
/// Its heading may follow the user and the data ([`title`](Self::title),
/// [`subheading`](Self::subheading)), widgets show above and below its content, and a table under its
/// form, of a resource's records or a [`TableSource`]'s rows ([`table`](Self::table)).
/// [`url`](Self::url) is its typed URL.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a panel page",
    label = "no `impl halogen::Page` for this type",
    note = "add `#[halogen::page(slug = \"..\", policy = ..)]` to an `impl {Self}` block with `fn components`"
)]
pub trait Page: PanelPage {
    /// What the page's form holds: a struct that derives `halogen::Input`, or `()` for a page without
    /// fields.
    type Data: Input;

    /// The page's heading and the title of its browser tab: words, or a key of a
    /// [`Catalog`](crate::i18n::Catalog), which resolves in the request's locale.
    fn title() -> Label;

    /// The label of its sidebar item, its title unless set.
    fn navigation_label() -> Label {
        Self::title()
    }

    /// The icon of its sidebar item, if any.
    const NAVIGATION_ICON: Option<Icon> = None;

    /// The [`NavigationGroup`](crate::NavigationGroup) of its item, such as `Some(&Desk::Newsroom)`, a
    /// value of the host's type of groups, which [`HasLabel`] names.
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> = None;

    /// Its item's place in its group, lowest first.
    const NAVIGATION_SORT: Option<i32> = None;

    /// The resource or the page whose item its item nests under, as in
    /// `navigation_parent_item = PostResource` on `#[halogen::page]`.
    const NAVIGATION_PARENT_ITEM: Option<NavigationParent> = None;

    /// The icon in place of its item's icon while the page is open, as in
    /// `navigation_active_icon = Icon::Settings2` on `#[halogen::page]`.
    const NAVIGATION_ACTIVE_ICON: Option<Icon> = None;

    /// Whether the sidebar has an item for the page.
    const SHOULD_REGISTER_NAVIGATION: bool = true;

    /// Whether the page submits its form, to [`submit`](Self::submit).
    const HAS_SUBMIT: bool = false;

    /// Whether the page has a discussion, as `#[halogen::page(.., discussions)]` gives it, which
    /// everyone who may open the page reads and posts in (see [`crate::discussions`]).
    const HAS_DISCUSSIONS: bool = false;

    /// How wide the page's content is at most, as in `max_content_width = Width::Full` on
    /// `#[halogen::page]`, or the panel's [`max_content_width`](crate::Panel::max_content_width).
    const MAX_CONTENT_WIDTH: Option<Width> = None;

    /// Whether the page needs the tenant's subscription, as `requires_tenant_subscription = true` on
    /// `#[halogen::page]` says, or `= false` as an exception under the panel's
    /// [`requires_tenant_subscription`](crate::Panel::requires_tenant_subscription). None follows the
    /// panel.
    const REQUIRES_TENANT_SUBSCRIPTION: Option<bool> = None;

    /// The policy method that [`authorize`](Self::authorize) checks, as `#[halogen::page(policy = SettingsPolicy::view)]`
    /// names it, which [`AnyPanel::abilities`](crate::AnyPanel::abilities) lists and
    /// [`Panel::authorize_with`](crate::Panel::authorize_with) answers for. None for a page that
    /// authorizes otherwise.
    const ABILITY: Option<crate::PolicyAbility> = None;

    /// Whether `user` may open the page, usually through a policy method. A user it denies neither
    /// sees the page's item nor may open or submit the page, which is a `403` with the denial's message.
    fn authorize(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// The page's form, built on `form`, as a resource's `form` builds on the form it is given.
    fn components(form: Form<Self::Data>) -> Form<Self::Data>;

    /// The data that the form starts from for `user`. `None`, by default, starts it from its fields'
    /// defaults.
    fn mount(user: &Self::User) -> impl Future<Output = laravel::Result<Option<Self::Data>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// The badge of its item for `user`, such as a count, which loads after the page: `None`, by
    /// default, for no badge, or a future of the badge, which may still find none:
    ///
    /// ```ignore
    /// fn navigation_badge(user: &User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
    ///     Some(async move { Ok(Some(Badge::new(count(user).await?))) })
    /// }
    /// ```
    fn navigation_badge(user: &Self::User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        let _ = user;
        None::<std::future::Ready<laravel::Result<Option<Badge>>>>
    }

    /// The actions in the page's header, built on `actions`: `actions.add::<RegenerateApiToken>()`,
    /// where `RegenerateApiToken` implements [`PageAction<Self>`](crate::action::PageAction). None by default.
    fn header_actions(actions: PageActions<Self>) -> PageActions<Self>
    where
        Self: Sized,
    {
        actions
    }

    /// Handles the form's validated `data`: the toast that the result names, or else "Saved.", and the
    /// page it leads to, or else the page itself. A client error such as `laravel::abort_with(409, "..")`
    /// shows its message as a danger toast, and the form keeps what the user typed. It runs in the
    /// panel's database transaction when the panel has one (see [`PanelPage::transaction`]).
    fn submit(user: &Self::User, data: Self::Data) -> impl Future<Output = laravel::Result<ActionResult>> + Send {
        let _ = (user, data);
        async { Err(laravel::abort(405)) }
    }

    /// Whether `user`, who may open the page, may also submit its form. A user it denies sees the
    /// form read-only, without its submit button, under the denial's message, and a submit of theirs
    /// is a `403` with that message. Every user who may open the page may submit it by default.
    fn authorize_submit(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let _ = user;
        async { Ok(Access::allow()) }
    }

    /// Whether `user` may edit and delete the others' messages in the page's discussion. Nobody may
    /// by default, and each author keeps their own.
    fn moderate_discussion(user: &Self::User) -> impl Future<Output = laravel::Result<bool>> + Send {
        let _ = user;
        async { Ok(false) }
    }

    /// The page's heading and the title of its browser tab for `user`, with the data that `mount`
    /// gave, when it gave some: its [`title`](Self::title) by default.
    fn heading(user: &Self::User, data: Option<&Self::Data>) -> String {
        let _ = (user, data);
        Self::title().text()
    }

    /// The line under the page's heading for `user`, with the data that `mount` gave: none by default.
    fn subheading(user: &Self::User, data: Option<&Self::Data>) -> Option<String> {
        let _ = (user, data);
        None
    }

    /// The label of the form's submit button for `user`, with the data that `mount` gave, which says
    /// what submitting does, such as "Register publication": "Save changes" by default.
    fn submit_label(user: &Self::User, data: Option<&Self::Data>) -> Option<String> {
        let _ = (user, data);
        None
    }

    /// The widgets above the page's content, built on `widgets` as a dashboard's are:
    /// `widgets.add::<NextMeetup>()`. Each shows to the users whom its `can_view` lets see it. None by
    /// default.
    fn header_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets
    }

    /// The widgets below the page's content, built on `widgets`. None by default.
    fn footer_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets
    }

    /// The table under the page's form, if any: a resource's records through its own table, or the
    /// rows of a [`TableSource`], such as a search engine's report. It is built for each request.
    fn table() -> Option<PageTable<Self::User>> {
        None
    }

    /// The page's absolute URL, which follows the panel's path, for a link such as a sidebar item's
    /// [`url_with`](crate::NavigationItem::url_with) or a notification's.
    ///
    /// # Errors
    ///
    /// Fails when no panel registers the page.
    fn url() -> laravel::Result<String>
    where
        Self: Sized,
    {
        Self::url_in::<Admin>()
    }

    /// The page's absolute URL in the panel `W`, which registers it at a slug of its own with
    /// [`Panel::page_with`](crate::Panel::page_with), as `CalendarPage::url_in::<Write>()`.
    ///
    /// # Errors
    ///
    /// Fails when the panel `W` doesn't register the page.
    fn url_in<W: PanelId>() -> laravel::Result<String>
    where
        Self: Sized,
    {
        laravel::url::route(pages::show::<Self, W>, crate::tenancy::route_params_in::<W>())
    }
}

/// A page of the panel, a schema [`Page`] or a [`CustomPage`](crate::custom::CustomPage): what the
/// actions in its header ([`PageAction`](crate::action::PageAction)) know of it, so that an action is
/// the same type whichever kind of page shows it. `#[halogen::page]` implements it for a schema page,
/// and every custom page has it from its `CustomPage`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a page of the panel",
    label = "no `impl halogen::Page` or `impl halogen::custom::CustomPage` for this type",
    note = "add `#[halogen::page(..)]` to an `impl {Self}` block, or implement `halogen::custom::CustomPage`"
)]
pub trait PanelPage: Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// The page's path segment under the panel, such as `settings`.
    const SLUG: &'static str;

    /// The [`Cluster`](crate::Cluster) that the page joins, as in `cluster = WebsiteCluster` on
    /// `#[halogen::page]`, a custom page's [`CLUSTER`](crate::custom::CustomPage::CLUSTER), or a
    /// dashboard's own: the page lives under the cluster's path, as `{panel}/website/settings`, and
    /// shows in the cluster's sub-navigation rather than the panel's navigation.
    const CLUSTER: Option<ClusterInfo> = None;

    /// Runs `write`, the page's submit or one of its actions, in a database transaction on the
    /// default connection when `enabled`, which the panel's
    /// [`database_transactions`](crate::Panel::database_transactions) sets, so that an error rolls
    /// back every query that it ran. `#[halogen::page]` implements it, and a custom page that writes
    /// implements it as `laravel::db::transaction(async move |_| write.await)` when `enabled`. It runs
    /// `write` alone by default.
    fn transaction<'a, T: Send + 'a>(enabled: bool, write: BoxFuture<'a, T>) -> BoxFuture<'a, T> {
        let _ = enabled;
        write
    }
}

/// The table under a schema page's form, which [`Page::table`] gives: a resource's records or a
/// [`TableSource`]'s rows. Its state lives under `table` in the page's query string, as
/// `table[page]=2`, and its visits reload it alone.
pub struct PageTable<U> {
    content: TableContent<U>,
}

impl<U> std::fmt::Debug for PageTable<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PageTable").finish_non_exhaustive()
    }
}

enum TableContent<U> {
    Resource(TableDefaults),
    Source(Box<dyn SourceTable<U>>),
}

impl<U: PanelUser> PageTable<U> {
    /// The records of the resource `R` in `R`'s own table, as the [`TableWidget`] narrows them, for
    /// the users whom `R`'s policy lets list them, as in
    /// `PageTable::resource(TableWidget::<CommentResource>::new().limit(10))`.
    pub fn resource<R: ModelResource>(table: TableWidget<R>) -> Self {
        Self {
            content: TableContent::Resource(table.into_defaults()),
        }
    }

    /// The rows that `source` reads for the user, in `table`. The panel refuses to boot when the
    /// table sorts, searches or filters in a way that the source doesn't offer (see
    /// [`source_problems`]). Its rows have no record pages or actions.
    pub fn source<S: TableSource<U>>(source: S, table: Table<S::Row>) -> Self {
        Self {
            content: TableContent::Source(Box::new(Sourced {
                source,
                table,
                user: PhantomData,
            })),
        }
    }

    /// What `owner`'s table claims that its source can't do.
    fn problems(&self, owner: &str) -> Vec<String> {
        match &self.content {
            TableContent::Resource(_) => Vec::new(),
            TableContent::Source(source) => source.problems(owner),
        }
    }

    /// The model whose resource lists the table's records, for a resource's table.
    fn model(&self) -> Option<TypeId> {
        match &self.content {
            TableContent::Resource(defaults) => Some(defaults.model()),
            TableContent::Source(_) => None,
        }
    }

    /// Whether `user` sees the table: a resource's table shows to the users whom the resource lets
    /// list its records, as a table widget does, and a source's to everyone who opens the page.
    pub(crate) async fn can_view(&self, panel: &AnyPanel<U>, user: &U) -> laravel::Result<bool> {
        match &self.content {
            TableContent::Resource(defaults) => can_list(panel, user, defaults.model()).await,
            TableContent::Source(_) => Ok(true),
        }
    }

    /// The table's data for `user` on the page at `slug`, from its own query in `query_string`.
    pub(crate) async fn data(
        self,
        panel: &AnyPanel<U>,
        user: &U,
        slug: &str,
        query_string: &str,
    ) -> laravel::Result<Value> {
        let query = scoped_query(query_string, TABLE);
        match self.content {
            TableContent::Resource(defaults) => {
                Ok(serde_json::to_value(table_page(panel, user, defaults, &query).await?)?)
            }
            TableContent::Source(source) => source.data(user, slug, &query).await,
        }
    }
}

/// The namespace of a page's table in the query string, and its prop.
pub(crate) const TABLE: &str = "table";

/// A [`TableSource`] with its table, its type erased.
trait SourceTable<U>: Send + Sync {
    fn problems(&self, owner: &str) -> Vec<String>;

    fn data<'a>(&'a self, user: &'a U, slug: &'a str, query_string: &'a str) -> BoxFuture<'a, Value>;
}

struct Sourced<U, S: TableSource<U>> {
    source: S,
    table: Table<S::Row>,
    user: PhantomData<fn(&U)>,
}

impl<U: PanelUser, S: TableSource<U>> SourceTable<U> for Sourced<U, S> {
    fn problems(&self, owner: &str) -> Vec<String> {
        source_problems::<U, S>(owner, &self.table)
    }

    /// The page of rows that the query asks for, as a table widget's data: a numbered page when the
    /// source counts its rows, or else one that offers the next page while this one is full.
    fn data<'a>(&'a self, user: &'a U, slug: &'a str, query_string: &'a str) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let table = self.table.to_schema();
            let query = TableQuery::parse(query_string).with_defaults(&table, query_string);
            let asked = SourceQuery::new(&self.table, &query);
            let page = self.source.records(&asked, user).await?;
            let full = page.rows.len() as u64 >= asked.per_page;
            let rows = page
                .rows
                .iter()
                .map(serde_json::to_value)
                .collect::<Result<Vec<_>, _>>()?;
            let records = match page.total {
                Some(total) => serde_json::to_value(Paginator::new(rows, total, asked.per_page, asked.page))?,
                // laravel-rust's `SimplePaginator` has no public constructor, so its JSON is written here.
                None => {
                    let from = (!rows.is_empty()).then(|| asked.offset() + 1);
                    let to = from.map(|from| from + rows.len() as u64 - 1);
                    json!({
                        "current_page": asked.page,
                        "data": rows,
                        "from": from,
                        "to": to,
                        "per_page": asked.per_page,
                        "next_page_url": full.then(|| format!("?{TABLE}[page]={}", asked.page + 1)),
                        "prev_page_url": (asked.page > 1).then(|| format!("?{TABLE}[page]={}", asked.page - 1)),
                    })
                }
            };
            let labels = Labels::new(<S::Row as Row>::NAME);
            let resource = schema::Resource {
                v: Version,
                slug: slug.to_owned(),
                model_label: labels.model_label.text(),
                plural_model_label: labels.plural_model_label.text(),
                navigation_label: labels.navigation_label.text(),
                record_route_key_name: <S::Row as Row>::KEY.to_owned(),
                table,
                ..schema::Resource::default()
            };
            Ok(json!({
                "resource": resource,
                "records": records,
                "can": {},
                "recordActions": {},
                "query": query,
                "paginated": self.table.is_paginated(),
            }))
        })
    }
}

/// A page that [`Panel::page`](crate::Panel::page) registered, with its form built once and its type
/// erased.
pub(crate) trait AnyPage<U>: Send + Sync + 'static {
    /// The `TypeId` of the page's type, which its handlers find it by.
    fn page_type(&self) -> TypeId;

    fn as_any(&self) -> &dyn Any;

    /// The page's path under the panel: its slug, after its cluster's when it joins one.
    fn slug(&self) -> &str;

    /// Its sidebar item, when it has one, before its group and visibility.
    fn navigation(&self) -> Option<Navigation>;

    /// The badge of its sidebar item for `user`, when the page has one.
    fn navigation_badge<'a>(&'a self, user: &'a U) -> Option<BoxFuture<'a, Option<Badge>>>;

    /// Whether `user` may open the page.
    fn can_access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;

    /// Whether `user` may open the page, with the denial's message.
    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access>;

    /// The policy method that [`authorize`](Self::authorize) checks, which
    /// [`AnyPanel::abilities`](crate::AnyPanel::abilities) lists: a schema page's, as its macro names it.
    fn ability(&self) -> Option<crate::PolicyAbility> {
        None
    }

    /// Whether the page has a discussion.
    fn has_discussions(&self) -> bool {
        false
    }

    /// Whether `user` may edit and delete the others' messages in the page's discussion.
    fn can_moderate_discussion<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        let _ = user;
        Box::pin(async { Ok(false) })
    }

    /// The actions in the page's header: the [`PageActions`] of the page's type.
    fn header_actions(&self) -> &dyn Any;

    /// The rules of the file field at `path` for which `user` uploads a file: one of the page's form,
    /// or with `action`, one of the modal of the action of that name in its header. The user must be
    /// allowed to open the page, to run the action and to change the field: a `403` otherwise, and a
    /// `404` for a path that names no file field.
    fn upload_rules<'a>(&'a self, user: &'a U, action: Option<&'a str>, path: &'a str) -> BoxFuture<'a, FileRules>;

    /// The related models of the page's relationship selects, by field, whose resources serve their
    /// options: a dashboard's filters' or a schema page's form's.
    fn related_models(&self) -> Vec<(&'static str, TypeId)> {
        Vec::new()
    }

    /// The model whose resource lists the records of the page's table, when it shows a resource's.
    fn table_model(&self) -> Option<TypeId> {
        None
    }

    /// The cluster that the page joins, if any.
    fn cluster(&self) -> Option<ClusterInfo> {
        None
    }

    /// The cluster that the page is the own page of, which leads to its members, if it is one.
    fn as_cluster(&self) -> Option<ClusterInfo> {
        None
    }

    /// Whether the page needs the tenant's subscription, or none to follow the panel.
    fn requires_tenant_subscription(&self) -> Option<bool> {
        None
    }

    /// Adds the page's routes to the panel's group of logged-in users.
    fn routes(&self, route: &mut Router);
}

/// What the sidebar shows of a page.
pub(crate) struct Navigation {
    pub label: Label,
    pub icon: Option<Icon>,
    pub group: Option<&'static (dyn HasLabel + Sync)>,
    pub sort: Option<i32>,
    pub parent: Option<NavigationParent>,
    pub active_icon: Option<Icon>,
}

/// The badge of a page's sidebar item for a user, which [`PageOptions::navigation_badge`] sets.
pub(crate) type BoxBadge<U> = Arc<dyn for<'a> Fn(&'a U) -> BoxFuture<'a, Option<Badge>> + Send + Sync>;

/// How one panel shows a page that several register, which [`Panel::page_with`] and
/// [`Panel::custom_page_with`] configure: its slug, and its sidebar item's label, group, sort and
/// badge, each the page's own unless set. The page's form, actions and access check are the same in
/// every panel.
///
/// ```ignore
/// Panel::new(PortalPolicy::view_portal)
///     .id::<Write>()
///     .custom_page_with::<CalendarPage>(|page| page.slug("meetups").navigation_label("Meetups").navigation_sort(2))
/// ```
///
/// [`Panel::page_with`]: crate::Panel::page_with
/// [`Panel::custom_page_with`]: crate::Panel::custom_page_with
pub struct PageOptions<U> {
    slug: Option<String>,
    /// The cluster in place of the page's.
    cluster: Option<ClusterInfo>,
    title: Option<Label>,
    label: Option<Label>,
    /// The group in place of the page's, `Some(None)` for none.
    group: Option<Option<&'static (dyn HasLabel + Sync)>>,
    sort: Option<i32>,
    badge: Option<BoxBadge<U>>,
}

impl<U> std::fmt::Debug for PageOptions<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PageOptions")
            .field("slug", &self.slug)
            .field("title", &self.title)
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl<U> PageOptions<U> {
    pub(crate) fn new() -> Self {
        Self {
            slug: None,
            cluster: None,
            title: None,
            label: None,
            group: None,
            sort: None,
            badge: None,
        }
    }

    /// The page's path segment in this panel, under its cluster's when it joins one.
    pub fn slug(mut self, slug: impl Into<String>) -> Self {
        self.slug = Some(slug.into());
        self
    }

    /// Files the page in `cluster` in this panel, in place of its own, such as
    /// `ClusterInfo::of::<WebsiteCluster>()`: its path goes under the cluster's, as
    /// `/admin/website/check-link`, and its item into the cluster's sub-navigation. A plugin's page
    /// joins a cluster of the application's this way, which its own declaration can't name. A page in
    /// a cluster takes no navigation group, since the cluster's item has one.
    pub fn cluster(mut self, cluster: ClusterInfo) -> Self {
        self.cluster = Some(cluster);
        self
    }

    /// The page's heading and the title of its browser tab in this panel, in place of its own and
    /// of its heading for the user: words, or a key of a [`Catalog`](crate::i18n::Catalog).
    pub fn title(mut self, title: impl Into<Label>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The label of its sidebar item in this panel: words, or a key of a
    /// [`Catalog`](crate::i18n::Catalog).
    pub fn navigation_label(mut self, label: impl Into<Label>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The sidebar group of its item in this panel, such as `&Group::Events`.
    pub fn navigation_group(mut self, group: &'static (dyn HasLabel + Sync)) -> Self {
        self.group = Some(Some(group));
        self
    }

    /// Leaves its sidebar item in this panel out of the groups, among the items that lead the sidebar,
    /// when the page's `NAVIGATION_GROUP` names a group that this panel doesn't have.
    pub fn without_navigation_group(mut self) -> Self {
        self.group = Some(None);
        self
    }

    /// The place of its sidebar item in its group in this panel.
    pub fn navigation_sort(mut self, sort: i32) -> Self {
        self.sort = Some(sort);
        self
    }

    /// The badge of its sidebar item in this panel, for each user, in place of the page's own:
    ///
    /// ```ignore
    /// page.navigation_badge_with(|user: &User| Box::pin(async move { Ok(Some(Badge::new(open_meetups(user).await?))) }))
    /// ```
    pub fn navigation_badge_with<F>(mut self, badge: F) -> Self
    where
        F: for<'a> Fn(&'a U) -> BoxFuture<'a, Option<Badge>> + Send + Sync + 'static,
    {
        self.badge = Some(Arc::new(badge));
        self
    }

    /// The page's path under the panel: the options' slug or else `slug`, under the path of the
    /// options' cluster, or else of `cluster`, the page's own.
    pub(crate) fn path(&self, slug: &str, cluster: Option<ClusterInfo>) -> String {
        let slug = self.slug.as_deref().unwrap_or(slug);
        self.cluster_or(cluster)
            .map_or_else(|| slug.to_owned(), |cluster| cluster.path(slug))
    }

    /// The options' cluster, or else `cluster`, the page's own.
    pub(crate) fn cluster_or(&self, cluster: Option<ClusterInfo>) -> Option<ClusterInfo> {
        self.cluster.or(cluster)
    }

    /// What keeps the page `name` from booting in this panel: a cluster and a navigation group both
    /// set, since a member of a cluster shows in the cluster's sub-navigation.
    pub(crate) fn problem(&self, name: &str) -> Option<String> {
        let (Some(cluster), Some(Some(group))) = (self.cluster, self.group) else {
            return None;
        };
        Some(format!(
            "the page `{name}` joins the cluster `{}` and the navigation group `{}` in this panel: a member of a \
             cluster shows in the cluster's sub-navigation, and the cluster's item takes the group, so give the \
             group to the cluster instead",
            cluster.name(),
            group.label()
        ))
    }

    /// The options' title, or else the page's `title`.
    pub(crate) fn title_or(&self, title: fn() -> Label) -> Label {
        self.title.clone().unwrap_or_else(title)
    }

    /// `navigation`, with the options' label, group and sort in place of the page's.
    pub(crate) fn navigation(&self, navigation: Navigation) -> Navigation {
        Navigation {
            label: self.label.clone().unwrap_or(navigation.label),
            icon: navigation.icon,
            group: self.group.unwrap_or(navigation.group),
            sort: self.sort.or(navigation.sort),
            ..navigation
        }
    }

    /// The badge for `user` that the options set, if they set one.
    pub(crate) fn badge<'a>(&'a self, user: &'a U) -> Option<BoxFuture<'a, Option<Badge>>> {
        self.badge.as_ref().map(|badge| badge(user))
    }
}

/// The page `P` with its form, its header actions and its widgets.
pub(crate) struct Registered<P: Page> {
    /// The page's path under the panel.
    path: String,
    /// How the panel shows it.
    options: PageOptions<P::User>,
    /// Adds its routes, as the panel's handlers that it was registered with.
    routes: fn(&Self, &mut Router),
    form: Form<P::Data>,
    actions: PageActions<P>,
    header_widgets: Vec<WidgetConfiguration<P::User>>,
    footer_widgets: Vec<WidgetConfiguration<P::User>>,
}

impl<P: Page> Registered<P> {
    /// The page's heading for `user`, with the data that `mount` gave: the panel's title for it, or
    /// else the page's heading.
    pub(crate) fn heading(&self, user: &P::User, data: Option<&P::Data>) -> String {
        self.options
            .title
            .as_ref()
            .map_or_else(|| P::heading(user, data), Label::text)
    }

    /// Builds the page's form for the panel `I`, which shows it as `options` say.
    pub(crate) fn new<I: PanelId>(options: PageOptions<P::User>) -> Self {
        Self {
            path: options.path(P::SLUG, P::CLUSTER),
            options,
            routes: Self::add_routes::<I>,
            form: P::components(Form::new()),
            actions: P::header_actions(PageActions::new()),
            header_widgets: P::header_widgets(Widgets::new()).into_vec(),
            footer_widgets: P::footer_widgets(Widgets::new()).into_vec(),
        }
    }

    /// What keeps the page from booting, each naming the page `name`: its fields' conditions read one
    /// another in a cycle, a field needs what a page hasn't (see [`field_problems`]), a widget in both
    /// its header and its footer, or placed on a resource's page, or a table that its source can't
    /// fill.
    pub(crate) fn problems(&self, name: &str) -> Vec<String> {
        let mut problems = Vec::new();
        for widget in &self.header_widgets {
            if self.footer_widgets.iter().any(|below| below.name() == widget.name()) {
                problems.push(format!(
                    "{name} shows the widget `{}` in both its header and its footer, whose data would share one prop",
                    widget.name(),
                ));
            }
        }
        for widget in self.header_widgets.iter().chain(&self.footer_widgets) {
            if !widget.pages().is_empty() {
                problems.push(format!(
                    "{name}'s widget `{}` is placed on a resource's page with `on`, but a page shows each of its \
                     widgets: leave `on` to a resource's header and footer widgets",
                    widget.name(),
                ));
            }
        }
        if let Some(table) = P::table() {
            problems.extend(table.problems(&format!("{name}'s table")));
        }
        if let Err(error) = self.form.check(&[]) {
            problems.push(format!("{name}'s form: {error}"));
        }
        if !P::HAS_SUBMIT {
            problems.extend(live_fields_problem(&self.form, &format!("{name}'s read-only form")));
            problems.extend(after_validation_problem(
                &self.form,
                &format!("{name}'s read-only form"),
            ));
        }
        problems.extend(form_action::problems::<P::User>(
            &format!("{name}'s form"),
            &self.form.actions().collect::<Vec<_>>(),
        ));
        if !P::HAS_SUBMIT {
            problems.extend(form_action::form_actions_problem(
                &self.form,
                &format!("{name}'s read-only form"),
            ));
        }
        problems.extend(field_problems(name, &self.form));
        problems
    }

    pub(crate) fn form(&self) -> &Form<P::Data> {
        &self.form
    }

    pub(crate) fn actions(&self) -> &PageActions<P> {
        &self.actions
    }

    /// The page's schema, with every field of its form.
    pub(crate) fn schema(&self) -> schema::Page {
        schema::Page {
            v: Version,
            slug: self.path.clone(),
            title: self.options.title_or(P::title).text(),
            subheading: None,
            form: self.form.to_schema(),
            has_submit: P::HAS_SUBMIT,
            submit_label: None,
            submit_denial: None,
            header_actions: self.actions.to_schema(),
            max_content_width: P::MAX_CONTENT_WIDTH,
        }
    }

    pub(crate) fn header_widgets(&self) -> &[WidgetConfiguration<P::User>] {
        &self.header_widgets
    }

    pub(crate) fn footer_widgets(&self) -> &[WidgetConfiguration<P::User>] {
        &self.footer_widgets
    }

    /// The operation of the page's form: a page that `submits` for the user edits the data that `mount`
    /// gave, or creates it from its fields' defaults, and one that doesn't shows it read-only.
    pub(crate) fn operation(mounted: bool, submits: bool) -> Operation {
        match (P::HAS_SUBMIT && submits, mounted) {
            (false, _) => Operation::View,
            (true, true) => Operation::Edit,
            (true, false) => Operation::Create,
        }
    }

    /// Validates `user`'s `input` against the form, as a resource's save does, with the `unique` rules
    /// of the columns that its fields' `unique_in` name, checks that each relationship select chooses
    /// one of the records that it offers `user` in `panel`, stores the uploads that its file fields
    /// submit, and decodes it into the page's data, with the files that settle once the submit's
    /// transaction ends. `mounted` is the data that the form started from, whose values the fields that the
    /// user may not change keep, whose choices its relationship selects may keep, and whose paths its
    /// file fields may keep. A Precognition request stops once its fields are valid.
    pub(crate) async fn validate(
        &self,
        panel: &AnyPanel<P::User>,
        user: &P::User,
        input: Map<String, Value>,
        mounted: Option<Map<String, Value>>,
    ) -> laravel::Result<(P::Data, StoredFiles)> {
        let operation = Self::operation(mounted.is_some(), true);
        let rules = laravel::validation::Rules::new();
        let validated = FormInput::validate(
            &self.form,
            operation,
            user,
            input,
            mounted.as_ref(),
            rules,
            &[],
            &[],
            unique_in(&self.form, None),
        )
        .await?;
        let related = related_resources(panel, &self.form);
        validated
            .check_relationships(&self.form, user, &related, mounted.as_ref(), None)
            .await?;
        validated
            .stop_precognition_after_step(&self.form, operation, user)
            .await?;
        let mut values = validated.into_values();
        let stored = mounted.clone().map(Value::Object);
        let files = store_files(
            &self.form,
            &UploadTarget::Page(self.path.clone()),
            &mut values,
            stored.as_ref(),
            None,
            &ItemKeys::default(),
        )
        .await?;
        for (name, value) in mounted.into_iter().flatten() {
            values.entry(name).or_insert(value);
        }
        match P::Data::decode(values) {
            Ok(data) => Ok((data, files)),
            Err(error) => {
                files.discard().await;
                Err(error)
            }
        }
    }
}

impl<P: Page> AnyPage<P::User> for Registered<P> {
    fn page_type(&self) -> TypeId {
        TypeId::of::<P>()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn slug(&self) -> &str {
        &self.path
    }

    fn navigation(&self) -> Option<Navigation> {
        P::SHOULD_REGISTER_NAVIGATION.then(|| {
            self.options.navigation(Navigation {
                label: P::navigation_label(),
                icon: P::NAVIGATION_ICON,
                group: P::NAVIGATION_GROUP,
                sort: P::NAVIGATION_SORT,
                parent: P::NAVIGATION_PARENT_ITEM,
                active_icon: P::NAVIGATION_ACTIVE_ICON,
            })
        })
    }

    fn navigation_badge<'a>(&'a self, user: &'a P::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        self.options
            .badge(user)
            .or_else(|| P::navigation_badge(user).map(|badge| Box::pin(badge) as BoxFuture<'a, Option<Badge>>))
    }

    fn can_access<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(P::authorize(user).await?.allowed()) })
    }

    fn authorize<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Access> {
        Box::pin(P::authorize(user))
    }

    fn ability(&self) -> Option<crate::PolicyAbility> {
        P::ABILITY
    }

    fn has_discussions(&self) -> bool {
        P::HAS_DISCUSSIONS
    }

    fn requires_tenant_subscription(&self) -> Option<bool> {
        P::REQUIRES_TENANT_SUBSCRIPTION
    }

    fn can_moderate_discussion<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, bool> {
        Box::pin(P::moderate_discussion(user))
    }

    fn header_actions(&self) -> &dyn Any {
        &self.actions
    }

    fn upload_rules<'a>(
        &'a self,
        user: &'a P::User,
        action: Option<&'a str>,
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        Box::pin(async move {
            P::authorize(user).await?.authorize()?;
            if let Some(action) = action {
                return self.actions.upload_rules(user, action, path).await;
            }
            if !P::HAS_SUBMIT {
                return Err(laravel::abort(404));
            }
            P::authorize_submit(user).await?.authorize()?;
            let operation = Self::operation(P::mount(user).await?.is_some(), true);
            let fields: Vec<_> = self.form.fields().collect();
            upload_rules(&fields, &self.form.access(user).await?, path, operation)
        })
    }

    fn related_models(&self) -> Vec<(&'static str, TypeId)> {
        related_models(&self.form)
    }

    fn table_model(&self) -> Option<TypeId> {
        P::table().and_then(|table| table.model())
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        self.options.cluster_or(P::CLUSTER)
    }

    fn routes(&self, route: &mut Router) {
        (self.routes)(self, route);
    }
}

impl<P: Page> Registered<P> {
    /// Adds the page's routes, to the handlers of the panel `I`.
    fn add_routes<I: PanelId>(&self, route: &mut Router) {
        let path = format!("/{}", self.path);
        route.get(&path, pages::show::<P, I>);
        if P::HAS_SUBMIT {
            route
                .patch(&path, pages::update::<P, I>)
                .middleware(HandlePrecognitiveRequests);
        }
        route
            .post(&format!("{path}/actions/{{action}}"), page_action_runs::store::<P, I>)
            .middleware(HandlePrecognitiveRequests);
        if P::HAS_SUBMIT {
            route.post(
                &format!("{path}/form-actions/{{action}}"),
                form_action_runs::pages::store::<P, I>,
            );
            route
                .post(&format!("{path}/form-state"), form_states::pages::store::<P, I>)
                .middleware(precognition::throttle());
            route.get(&format!("{path}/fields/{{field}}/options"), pages::options::<P, I>);
        }
        if P::HAS_DISCUSSIONS {
            crate::http::handlers::discussions::page_routes::<P, I>(route, &path);
        }
    }
}

/// A page of one record of a resource, such as a post's SEO preview or the contact details of a
/// member of the staff: a form typed by its data, as a [`Page`]'s is, that `mount` fills from the
/// record and `submit` writes back to it.
///
/// `#[halogen::page(resource = PostResource, record)]` implements it for an `impl` block:
///
/// ```ignore
/// #[halogen::page(resource = PostResource, record, navigation_icon = Icon::Search)]
/// impl SeoPreviewPage {
///     fn components(form: Form<SeoPreview>) -> Form<SeoPreview> {
///         form.components((TextEntry::new(SeoPreview::title), TextEntry::new(SeoPreview::url)))
///     }
///
///     async fn mount(_user: &User, post: &Post) -> laravel::Result<SeoPreview> {
///         Ok(SeoPreview { title: post.title.clone(), url: format!("/posts/{}", post.slug) })
///     }
/// }
/// ```
///
/// The page lives at `{panel}/{resource}/{key}/{slug}` and shows in the record's sub-navigation,
/// which lists it with [`SubNavigation::page`]. The compiler checks that the page is one of the
/// resource's own: a page of a post can't be listed under a meetup. The record is the one that the
/// resource's query scope gives the user, which its policy lets them view, and the page's
/// [`authorize`](Self::authorize) decides then, by default the policy's `view`. A page without
/// `submit` shows its form read-only, as does one whose
/// [`authorize_submit`](Self::authorize_submit), by default the policy's `update`, denies the user.
///
/// Its form takes what a schema page's does: its selects load their options from
/// `{slug}/fields/{field}/options` under the record, a relationship select's from its related
/// model's resource, its file fields upload for the page on that record, and `unique_in` checks a
/// column, ignoring the record when the column is its model's. Each of them asks the page's
/// `authorize` and `authorize_submit`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a record page",
    label = "no `impl halogen::RecordPage` for this type",
    note = "add `#[halogen::page(resource = PostResource, record)]` to an `impl {Self}` block with `fn components` \
            and `fn mount`"
)]
pub trait RecordPage: Send + Sync + 'static {
    /// The resource whose records the page shows.
    type Resource: ModelResource;

    /// The data of the page's form, a struct that derives [`Input`](crate::Input).
    type Data: Input;

    /// The page's path segment under its record, such as `seo-preview`.
    const SLUG: &'static str;

    /// The page's heading: words, or a key of a [`Catalog`](crate::i18n::Catalog), which resolves in
    /// the request's locale.
    fn title() -> Label;

    /// The text of the page's item in the record's sub-navigation.
    fn navigation_label() -> Label {
        Self::title()
    }

    /// The icon of the page's item in the record's sub-navigation.
    const NAVIGATION_ICON: Option<Icon> = None;

    /// Whether the page has a `submit`, without which its form is read-only.
    const HAS_SUBMIT: bool = false;

    /// The page's content width, or the panel's.
    const MAX_CONTENT_WIDTH: Option<Width> = None;

    /// Whether `user` may open the page on `record`: the resource's policy's `view` by default.
    fn authorize(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        <Self::Resource as ModelResource>::check(user, record, RecordAbility::View)
    }

    /// The page's form.
    fn components(form: Form<Self::Data>) -> Form<Self::Data>;

    /// The form's data, read from `record`.
    fn mount(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
    ) -> impl Future<Output = laravel::Result<Self::Data>> + Send;

    /// Writes `data`, which the fields' rules validated, to `record`.
    fn submit(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
        data: Self::Data,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send {
        let _ = (user, record, data);
        async { Err(laravel::abort(404)) }
    }

    /// Whether `user` may submit the page's form on `record`: the resource's policy's `update` by
    /// default. A denial shows the form read-only, under its message.
    fn authorize_submit(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        <Self::Resource as ModelResource>::check(user, record, RecordAbility::Update)
    }

    /// The page's heading for `user` on `record`: its [`title`](Self::title) by default.
    fn heading(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
        data: &Self::Data,
    ) -> String {
        let _ = (user, record, data);
        Self::title().text()
    }

    /// Runs `write`, the page's submit, in a database transaction when `enabled`, as
    /// [`PanelPage::transaction`] does. `#[halogen::page]` implements it.
    fn transaction<'a, T: Send + 'a>(enabled: bool, write: BoxFuture<'a, T>) -> BoxFuture<'a, T> {
        let _ = enabled;
        write
    }

    /// The page's URL on `record`, as in `SeoPreviewPage::url(&post)`.
    ///
    /// # Errors
    ///
    /// Fails when no panel registers the resource.
    fn url(record: &<Self::Resource as ModelResource>::Model) -> laravel::Result<String>
    where
        Self: Sized,
    {
        let record = <Self::Resource as ModelResource>::record_url(record, crate::resource::RecordPage::View)?;
        Ok(format!("{record}/{}", Self::SLUG))
    }
}

/// The record page `P` with its form, built once.
pub(crate) struct RegisteredRecordPage<P: RecordPage> {
    form: Form<P::Data>,
}

impl<P: RecordPage> RegisteredRecordPage<P>
where
    <P::Resource as ModelResource>::User: PanelUser,
{
    pub(crate) fn form(&self) -> &Form<P::Data> {
        &self.form
    }

    /// Validates `user`'s `input` against the form on `record`, the page at `path`, starting from
    /// `mounted`, the data that the form started from, as a schema page's save does (see
    /// [`Registered::validate`]): its `unique_in` rules ignore `record`, its relationship selects
    /// choose among the records that they offer `user` in `panel`, and its file fields store the
    /// uploads for the page on that record. It decodes the input into the page's data, with the
    /// files that settle once the submit's transaction ends. A Precognition request stops once its
    /// fields are valid.
    pub(crate) async fn validate(
        &self,
        panel: &AnyPanel<<P::Resource as ModelResource>::User>,
        user: &<P::Resource as ModelResource>::User,
        record: &<P::Resource as ModelResource>::Model,
        path: &str,
        input: Map<String, Value>,
        mounted: Map<String, Value>,
    ) -> laravel::Result<(P::Data, StoredFiles)> {
        let validated = FormInput::validate(
            &self.form,
            Operation::Edit,
            user,
            input,
            Some(&mounted),
            laravel::validation::Rules::new(),
            &[],
            &[],
            unique_in(&self.form, Some(record)),
        )
        .await?;
        let related = related_resources(panel, &self.form);
        validated
            .check_relationships(&self.form, user, &related, Some(&mounted), None)
            .await?;
        Precognition::stop()?;
        let mut values = validated.into_values();
        let stored = Value::Object(mounted.clone());
        let target = UploadTarget::RecordPage(path.to_owned());
        let files = store_files(
            &self.form,
            &target,
            &mut values,
            Some(&stored),
            None,
            &ItemKeys::default(),
        )
        .await?;
        for (name, value) in mounted {
            values.entry(name).or_insert(value);
        }
        match P::Data::decode(values) {
            Ok(data) => Ok((data, files)),
            Err(error) => {
                files.discard().await;
                Err(error)
            }
        }
    }
}

/// A record page, with its form built once and its type erased.
pub(crate) trait AnyRecordPage<U>: Send + Sync {
    fn slug(&self) -> &'static str;

    fn label(&self) -> String;

    fn icon(&self) -> Option<Icon>;

    /// What keeps the page from booting, each naming the page under the resource `owner`.
    fn problems(&self, owner: &str) -> Vec<String>;

    /// Whether `user` may open the page on `record`, a record of its resource's model.
    fn allows<'a>(&'a self, user: &'a U, record: &'a (dyn Any + Send + Sync)) -> BoxFuture<'a, bool>;

    /// The page on `record`, whose version token is `version`, under `frame`'s path, breadcrumbs and
    /// sub-navigation.
    fn show<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        record: Owner,
        version: Option<Value>,
        frame: RecordFrame,
    ) -> BoxFuture<'a, inertia::Page>;

    /// Submits the page's form on the record of `resource` whose route key is `key`, then goes back to
    /// the page.
    fn update<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        resource: &'a dyn Resource<U>,
        key: &'a str,
        input: Map<String, Value>,
    ) -> BoxFuture<'a, Response>;

    /// The options of the select `field` of the page's form on `record` for `user`, which `search` and
    /// `parent` narrow (see [`form_options`]), under the page's `authorize` and `authorize_submit`: a
    /// page without `submit` is a `404`.
    fn options<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        record: &'a (dyn Any + Send + Sync),
        field: &'a str,
        search: Option<&'a str>,
        parent: Value,
    ) -> BoxFuture<'a, Vec<SelectOption>>;

    /// The rules of the file field at `path` of the page's form on `record`, for which `user` uploads
    /// a file, under the page's `authorize` and `authorize_submit`: a `403` when either denies them or
    /// they may not change the field, and a `404` for a page without `submit` or a path that names no
    /// file field.
    fn upload_rules<'a>(
        &'a self,
        user: &'a U,
        record: &'a (dyn Any + Send + Sync),
        path: &'a str,
    ) -> BoxFuture<'a, FileRules>;

    /// The related models of the page's relationship selects, by field, whose resources serve their
    /// options.
    fn related_models(&self) -> Vec<(&'static str, TypeId)>;
}

/// Where a record's page shows: its path under the panel, such as `posts/12/seo-preview`, its
/// breadcrumbs and the record's sub-navigation, with its badges.
pub(crate) struct RecordFrame {
    pub slug: String,
    pub breadcrumbs: Vec<schema::Breadcrumb>,
    pub sub_navigation: Vec<schema::SubNavigationItem>,
    pub sub_navigation_badges: Option<inertia::Prop>,
}

impl<P: RecordPage> AnyRecordPage<<P::Resource as ModelResource>::User> for RegisteredRecordPage<P>
where
    <P::Resource as ModelResource>::User: PanelUser,
{
    fn slug(&self) -> &'static str {
        P::SLUG
    }

    fn label(&self) -> String {
        P::navigation_label().text()
    }

    fn icon(&self) -> Option<Icon> {
        P::NAVIGATION_ICON
    }

    fn problems(&self, owner: &str) -> Vec<String> {
        let name = format!("{owner}'s record page `{}`", P::SLUG);
        let mut problems = Vec::new();
        if let Err(error) = self.form.check(&[]) {
            problems.push(format!("{name}'s form: {error}"));
        }
        problems.extend(live_fields_problem(&self.form, &format!("{name}'s form")));
        problems.extend(after_validation_problem(&self.form, &format!("{name}'s form")));
        problems.extend(form_action::form_actions_problem(&self.form, &format!("{name}'s form")));
        if RESERVED_SLUGS.contains(&P::SLUG) {
            problems.push(format!(
                "{name} takes the path of one of the record's own routes: give it another slug"
            ));
        }
        problems.extend(field_problems(&name, &self.form));
        problems
    }

    fn allows<'a>(
        &'a self,
        user: &'a <P::Resource as ModelResource>::User,
        record: &'a (dyn Any + Send + Sync),
    ) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let record = record.downcast_ref().ok_or_else(|| laravel::abort(500))?;
            Ok(P::authorize(user, record).await?.allowed())
        })
    }

    fn show<'a>(
        &'a self,
        panel: &'a AnyPanel<<P::Resource as ModelResource>::User>,
        user: &'a <P::Resource as ModelResource>::User,
        record: Owner,
        version: Option<Value>,
        frame: RecordFrame,
    ) -> BoxFuture<'a, inertia::Page> {
        Box::pin(async move { pages::record::show(self, panel, user, record.downcast()?, version, frame).await })
    }

    fn update<'a>(
        &'a self,
        panel: &'a AnyPanel<<P::Resource as ModelResource>::User>,
        user: &'a <P::Resource as ModelResource>::User,
        resource: &'a dyn Resource<<P::Resource as ModelResource>::User>,
        key: &'a str,
        input: Map<String, Value>,
    ) -> BoxFuture<'a, Response> {
        Box::pin(async move { pages::record::update(self, panel, user, resource, key, input).await })
    }

    fn options<'a>(
        &'a self,
        panel: &'a AnyPanel<<P::Resource as ModelResource>::User>,
        user: &'a <P::Resource as ModelResource>::User,
        record: &'a (dyn Any + Send + Sync),
        field: &'a str,
        search: Option<&'a str>,
        parent: Value,
    ) -> BoxFuture<'a, Vec<SelectOption>> {
        Box::pin(async move {
            let record = record.downcast_ref().ok_or_else(|| laravel::abort(500))?;
            pages::record::authorize_submit::<P>(user, record).await?;
            let access = self.form.access(user).await?;
            form_options(panel, user, &self.form, &access, field, search, parent).await
        })
    }

    fn upload_rules<'a>(
        &'a self,
        user: &'a <P::Resource as ModelResource>::User,
        record: &'a (dyn Any + Send + Sync),
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        Box::pin(async move {
            let record = record.downcast_ref().ok_or_else(|| laravel::abort(500))?;
            pages::record::authorize_submit::<P>(user, record).await?;
            let fields: Vec<_> = self.form.fields().collect();
            upload_rules(&fields, &self.form.access(user).await?, path, Operation::Edit)
        })
    }

    fn related_models(&self) -> Vec<(&'static str, TypeId)> {
        related_models(&self.form)
    }
}

/// What keeps the fields of `form`, a page's, from showing, each naming the page `name`: a `unique`
/// rule without the column that `unique_in` names, since a page's data has no table, a relationship
/// select whose related model is unknown, so that no resource can serve its options, and one that
/// opens an option form, which only a resource's form serves.
fn field_problems<M: 'static>(name: &str, form: &Form<M>) -> Vec<String> {
    let fields = form
        .fields()
        .map(|field| (field.name().to_owned(), field))
        .chain(item_form_fields(form.fields()));
    fields
        .filter_map(|(path, field)| {
            let options = field.relationship();
            let need = if field.is_unique() && !field.has_unique_in() {
                "a `unique` rule needs a table: name the column it checks with `unique_in`"
            } else if options.is_some_and(|options| options.model().is_none()) {
                "its related model is unknown, so no resource can serve its options"
            } else if options.is_some_and(|options| options.has_create_option_form() || options.has_edit_option_form())
            {
                "a page serves no option form: create and edit the record on its resource's pages"
            } else {
                return None;
            };
            Some(format!("{name} can't show `{path}`: {need}"))
        })
        .collect()
}

/// The `unique` rules of `form`'s fields, which their `unique_in` name, ignoring `record`, the
/// record that the form edits, when it is a record of the column's model. A form without a table of
/// its own, a page's, an action modal's or an auth page's, refuses a `unique` field without
/// `unique_in` before it validates.
pub(crate) fn unique_in<'a, M: 'static>(
    form: &'a Form<M>,
    record: Option<&'a (dyn Any + Send + Sync)>,
) -> impl FnMut(&'static str) -> laravel::validation::Rule + 'a {
    move |name| {
        form.fields()
            .find(|field| field.name() == name)
            .and_then(|field| field.unique_in_rule(record))
            .expect("a form without a table refuses a `unique` field without `unique_in`")
    }
}

/// The path of the record page at `page` under the record whose route key is `key`, of the resource
/// at `resource`, as the page's schema gives it: `posts/12/seo-preview`, or under a cluster's path,
/// `website/redirects/3/preview`.
pub(crate) fn record_page_path(resource: &str, key: &str, page: &str) -> String {
    format!("{resource}/{}/{page}", key_segment(key))
}

/// The resource's slug, the record's route key and the page's slug of a record page's path, as
/// [`record_page_path`] writes it. None for a path that has no three of them.
pub(crate) fn parse_record_page_path(path: &str) -> Option<(&str, String, &str)> {
    let (rest, page) = path.rsplit_once('/')?;
    let (resource, key) = rest.rsplit_once('/')?;
    let key = percent_encoding::percent_decode_str(key).decode_utf8().ok()?;
    let found = !resource.is_empty() && !key.is_empty() && !page.is_empty();
    found.then(|| (resource, key.into_owned(), page))
}

/// The path segment of the relation page of the relationship `relationship` under a record, in kebab
/// case as every segment of the panel's URLs: `agenda-items` for `agenda_items`.
pub(crate) fn relation_slug(relationship: &str) -> String {
    relationship.replace('_', "-")
}

/// The path segments under a record that its own routes take, which no page of the record may.
pub(crate) const RESERVED_SLUGS: [&str; 8] = [
    "edit",
    "columns",
    "fields",
    "actions",
    "relations",
    "discussion",
    "access-tokens",
    "ai-clients",
];

/// The pages of a record of the resource `R`, in the order of its sub-navigation, which its
/// `fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self>` lists:
///
/// ```ignore
/// fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
///     pages
///         .view()
///         .edit()
///         .relation::<CommentsRelationManager>()
///         .page::<SeoPreviewPage>()
/// }
/// ```
///
/// The record's pages show the items of the pages that the user may open: the View page under the
/// policy's `view`, the edit page under its `update`, a [`RecordPage`] under its `authorize`, and a
/// relation page and a nested resource's list under their resource's `view_any`.
pub struct SubNavigation<R: ModelResource> {
    pages: Vec<SubNavigationPage<R::User>>,
    resource: PhantomData<fn() -> R>,
}

impl<R: ModelResource> std::fmt::Debug for SubNavigation<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SubNavigation").finish_non_exhaustive()
    }
}

/// A page of a record's [`SubNavigation`], with its type erased.
pub struct SubNavigationPage<U> {
    kind: SubPage<U>,
}

impl<U> std::fmt::Debug for SubNavigationPage<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SubNavigationPage").finish_non_exhaustive()
    }
}

pub(crate) enum SubPage<U> {
    View,
    Edit,
    Page(Arc<dyn AnyRecordPage<U>>),
    Relation(RelationManager<U>),
    Nested { model: TypeId },
}

impl<R: ModelResource> SubNavigation<R>
where
    R::User: PanelUser,
{
    /// No pages.
    pub fn new() -> Self {
        Self {
            pages: Vec::new(),
            resource: PhantomData,
        }
    }

    /// The record's View page.
    pub fn view(self) -> Self {
        self.push(SubPage::View)
    }

    /// The record's edit page.
    pub fn edit(self) -> Self {
        self.push(SubPage::Edit)
    }

    /// The record page `P`, at its slug under the record.
    pub fn page<P: RecordPage<Resource = R>>(self) -> Self {
        let page = RegisteredRecordPage::<P> {
            form: P::components(Form::new()),
        };
        self.push(SubPage::Page(Arc::new(page)))
    }

    /// The relation manager `M` as a page of its own, at its relation's name under the record, as
    /// `posts/12/comments`: its table alone, whose rows' and header's actions run as they do in a
    /// manager's tab. The page's writes need the owner's `view` alone, and the related resource's
    /// policy authorizes each of them.
    pub fn relation<M>(self) -> Self
    where
        M: ManagesRelation<R::User> + OwnedBy<R::Model> + Default,
    {
        self.push(SubPage::Relation(RelationManager::page::<M>()))
    }

    /// The list of the nested resource `N`, whose parent is `R`, at its slug under the record, as
    /// `meetups/12/agenda-items`.
    pub fn resource<N>(self) -> Self
    where
        N: NestedResource<Parent = R>,
    {
        self.push(SubPage::Nested {
            model: TypeId::of::<N::Model>(),
        })
    }

    fn push(mut self, kind: SubPage<R::User>) -> Self {
        self.pages.push(SubNavigationPage { kind });
        self
    }

    /// The pages, in order.
    pub fn into_vec(self) -> Vec<SubNavigationPage<R::User>> {
        self.pages
    }
}

impl<R: ModelResource> Default for SubNavigation<R>
where
    R::User: PanelUser,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<U> SubNavigationPage<U> {
    pub(crate) fn kind(&self) -> &SubPage<U> {
        &self.kind
    }

    /// The relation manager of a relation page, which joins the resource's managers.
    pub fn relation_manager(&self) -> Option<&RelationManager<U>> {
        match &self.kind {
            SubPage::Relation(manager) => Some(manager),
            _ => None,
        }
    }
}

impl<U: PanelUser> SubNavigationPage<U> {
    /// What keeps the pages `pages` of the resource `owner` from booting: a page listed twice, a
    /// record page's own problems, and a relation page whose manager shows for some owners only.
    pub fn problems(pages: &[Self], owner: &str) -> Vec<String> {
        let mut problems = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        for page in pages {
            let key = match &page.kind {
                SubPage::View => "view".to_owned(),
                SubPage::Edit => "edit".to_owned(),
                SubPage::Page(page) => {
                    problems.extend(page.problems(owner));
                    page.slug().to_owned()
                }
                SubPage::Relation(manager) => {
                    let manager = manager.manager();
                    if manager.has_visibility() {
                        problems.push(format!(
                            "{owner}'s relation page `{}` has `is_visible`, which a page of the record's \
                             sub-navigation can't follow: show it as a tab of `relation_managers` instead",
                            manager.relationship(),
                        ));
                    }
                    relation_slug(manager.relationship())
                }
                SubPage::Nested { model } => format!("{model:?}"),
            };
            if seen.contains(&key) {
                problems.push(format!("{owner}'s sub-navigation lists `{key}` twice"));
            }
            seen.push(key);
        }
        problems
    }
}

/// A resource nested under the resource [`Parent`](Self::Parent)'s records, which
/// `#[halogen::resource(parent = MeetupResource, parent_relationship = AgendaItem::meetup)]`
/// implements: its pages live under a parent record, as `/meetups/12/agenda-items/3`, and reach
/// only that record's related records.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't nested under a resource",
    label = "no `parent` in this resource's `#[halogen::resource(..)]`",
    note = "nest it with `#[halogen::resource(parent = MeetupResource, parent_relationship = AgendaItem::meetup)]`"
)]
pub trait NestedResource: ModelResource {
    /// The resource of the records that the resource's records belong to.
    type Parent: ModelResource;
}

/// What keeps the nested resource `resource` at `slug` from booting: a slug that one of its parent
/// record's own routes takes, which its list at `{parent}/{key}/{slug}` would shadow.
pub fn nested_problems(resource: &str, slug: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if RESERVED_SLUGS.contains(&slug) || slug == "create" {
        problems.push(format!(
            "{resource}'s slug `{slug}` is one of its parent record's own routes: give it another"
        ));
    }
    problems
}

/// Which of a record's pages shows, which its sub-navigation marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ActivePage<'a> {
    View,
    Edit,
    Slug(&'a str),
}

/// The items of `resource`'s sub-navigation on `record`, whose route key is `key`, that `user` may
/// open, with `active` marked.
pub(crate) async fn sub_navigation<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    record: &(dyn Any + Send + Sync),
    key: &str,
    active: ActivePage<'_>,
) -> laravel::Result<Vec<schema::SubNavigationItem>> {
    let base = panel.url(&format!("/{}/{}", resource.identity().slug(), key_segment(key)));
    let mut items = Vec::new();
    // Every page of the record but its edit page shows the record, which the user must be able to view.
    let can_view = resource
        .authorization()
        .access(user, record, RecordAbility::View)
        .await?
        .allowed();
    for page in resource.navigation().sub_navigation() {
        let (label, icon, url, allowed, is_active) = match &page.kind {
            SubPage::View => (
                panel.trans("resources.pages.view.breadcrumb", &[]),
                Some(Icon::Eye),
                base.clone(),
                can_view,
                active == ActivePage::View,
            ),
            SubPage::Edit => (
                panel.trans("resources.pages.edit.breadcrumb", &[]),
                Some(Icon::Pencil),
                format!("{base}/edit"),
                resource
                    .authorization()
                    .access(user, record, RecordAbility::Update)
                    .await?
                    .allowed(),
                active == ActivePage::Edit,
            ),
            SubPage::Page(page) => (
                page.label(),
                page.icon(),
                format!("{base}/{}", page.slug()),
                can_view && page.allows(user, record).await?,
                active == ActivePage::Slug(page.slug()),
            ),
            SubPage::Relation(manager) => {
                let manager = manager.manager();
                let allowed = can_view
                    && match panel.resource_of(manager.related_model()) {
                        Some(related) => related.authorization().can_view_any(Some(user)).await?,
                        None => false,
                    };
                (
                    manager.label(),
                    manager.icon(),
                    format!("{base}/{}", relation_slug(manager.relationship())),
                    allowed,
                    active == ActivePage::Slug(&relation_slug(manager.relationship())),
                )
            }
            SubPage::Nested { model } => {
                let Some(nested) = panel.nested_resource_of(resource, *model) else {
                    continue;
                };
                (
                    nested.navigation().navigation_label(),
                    nested.navigation().navigation_icon(),
                    format!("{base}/{}", nested.identity().slug()),
                    can_view && nested.authorization().can_view_any(Some(user)).await?,
                    active == ActivePage::Slug(nested.identity().slug()),
                )
            }
        };
        if allowed {
            items.push(schema::SubNavigationItem {
                label,
                icon,
                url,
                is_active,
            });
        }
    }
    Ok(items)
}

/// The badges of `resource`'s sub-navigation on the record whose route key is `key`, by the items'
/// URLs, as the deferred `subNavigationBadges`, which the page loads after it shows, so that counting
/// doesn't hold up the visit: the `navigation_badge` of each resource nested under the record that
/// has one, bound to the record, for a user who may list its records. In a panel that broadcasts, a
/// write of those records reloads them, as it reloads the navigation's badges. None when no item
/// has a badge.
pub(crate) async fn sub_navigation_badges<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
) -> laravel::Result<Option<inertia::Prop>> {
    // A nested resource that has a badge offers one before a parent record binds it, which counts nothing.
    let nested: Vec<&Arc<dyn Resource<U>>> = resource
        .navigation()
        .sub_navigation()
        .iter()
        .filter_map(|page| match page.kind {
            SubPage::Nested { model } => panel.nested_resource_of(&**resource, model),
            _ => None,
        })
        .filter(|nested| nested.navigation().navigation_badge(user).is_some())
        .collect();
    if nested.is_empty() {
        return Ok(None);
    }
    let mut listeners = Vec::new();
    if crate::broadcast::is_connected(panel) {
        let tenant = crate::tenancy::current_segment();
        for nested in &nested {
            // The bound resource's channel is the one that its writes under this record are heard on.
            let path = record_page_path(resource.identity().slug(), key, nested.identity().slug());
            let bound = panel.resource_at(user, &path).await?;
            if bound.authorization().can_view_any(Some(user)).await? {
                listeners.extend(crate::broadcast::resource_listeners(
                    &panel.channel_path(),
                    tenant.as_deref(),
                    &*bound,
                )?);
            }
        }
    }
    let badged: Vec<String> = nested
        .iter()
        .map(|nested| nested.identity().slug().to_owned())
        .collect();
    let (panel, user, resource, key) = (panel.clone(), user.clone(), Arc::clone(resource), key.to_owned());
    let badges = inertia::defer(async move || {
        let mut badges = std::collections::BTreeMap::new();
        for slug in badged {
            let path = record_page_path(resource.identity().slug(), &key, &slug);
            let bound = panel.resource_at(&user, &path).await?;
            if !bound.authorization().can_view_any(Some(&user)).await? {
                continue;
            }
            let Some(badge) = bound.navigation().navigation_badge(&user) else {
                continue;
            };
            if let Some(badge) = badge.await? {
                badges.insert(panel.url(&format!("/{path}")), badge.into_schema());
            }
        }
        Ok::<_, laravel::Error>(badges)
    });
    Ok(Some(match listeners.is_empty() {
        true => badges,
        false => crate::broadcast::live(badges, &listeners),
    }))
}

/// The breadcrumbs of the page titled `page` of `record`, whose route key is `key`, under
/// `resource`'s: its cluster's, when it joins one, its list, the record, then the page.
pub(crate) fn record_breadcrumbs<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    record: &(dyn Any + Send + Sync),
    key: &str,
    page: String,
) -> laravel::Result<Vec<schema::Breadcrumb>> {
    let schema = resource.schema().declared();
    let list = panel.url(&format!("/{}", schema.slug));
    let mut breadcrumbs: Vec<_> = resource
        .identity()
        .cluster()
        .map(|cluster| cluster.breadcrumb(panel))
        .into_iter()
        .chain(schema.breadcrumbs)
        .collect();
    breadcrumbs.push(schema::Breadcrumb {
        title: schema.navigation_label,
        url: Some(list.clone()),
    });
    breadcrumbs.push(schema::Breadcrumb {
        title: resource.identity().record_title(record)?,
        url: Some(format!("{list}/{}", key_segment(key))),
    });
    breadcrumbs.push(schema::Breadcrumb { title: page, url: None });
    Ok(breadcrumbs)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Events;

    impl HasLabel for Events {
        fn label(&self) -> String {
            "Events".to_owned()
        }
    }

    static EVENTS: Events = Events;

    fn group(options: &PageOptions<()>, page: Option<&'static (dyn HasLabel + Sync)>) -> Option<String> {
        let navigation = Navigation {
            label: "Calendar".into(),
            icon: None,
            group: page,
            sort: None,
            parent: None,
            active_icon: None,
        };
        options.navigation(navigation).group.map(HasLabel::label)
    }

    struct Website;

    impl crate::Cluster for Website {
        const SLUG: &'static str = "website";
        const TITLE: &'static str = "Website";
    }

    #[test]
    fn a_registrations_cluster_takes_the_page_under_its_path_in_place_of_the_pages_own() {
        let website = ClusterInfo::of::<Website>();
        let filed = PageOptions::<()>::new().cluster(website);
        assert_eq!(filed.path("check-link", None), "website/check-link");
        assert_eq!(filed.slug("links").path("check-link", None), "website/links");
        assert_eq!(PageOptions::<()>::new().path("check-link", None), "check-link");
        assert_eq!(
            PageOptions::<()>::new().path("check-link", Some(website)),
            "website/check-link"
        );
        assert!(
            PageOptions::<()>::new()
                .cluster(website)
                .problem("CheckLinkPage")
                .is_none()
        );
        let grouped = PageOptions::<()>::new().cluster(website).navigation_group(&EVENTS);
        assert_eq!(
            grouped
                .problem("CheckLinkPage")
                .as_deref()
                .map(|problem| problem.split(':').next()),
            Some(Some(
                "the page `CheckLinkPage` joins the cluster `Website` and the navigation group `Events` in this panel"
            ))
        );
    }

    #[test]
    fn a_pages_unique_field_names_its_table_and_its_selects_open_no_option_form() {
        use crate::form::{Select, TextInput, Textarea};
        use crate::model_column::fixtures::{Post, User};

        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).unique(),
            Textarea::new(Post::BODY).unique_in(User::EMAIL),
            Select::relationship(Post::ID, User::NAME).create_option_form(),
        ));
        assert_eq!(
            field_problems("The `settings` page", &form),
            [
                "The `settings` page can't show `title`: a `unique` rule needs a table: name the column it checks \
                 with `unique_in`",
                "The `settings` page can't show `id`: a page serves no option form: create and edit the record on \
                 its resource's pages",
            ]
        );
        assert!(form.fields().nth(1).unwrap().unique_in_rule(None).is_some());
    }

    #[test]
    fn a_record_pages_path_reads_back_into_its_resource_key_and_page() {
        let path = record_page_path("website/redirects", "a/b c", "preview");
        assert_eq!(path, "website/redirects/a%2Fb%20c/preview");
        assert_eq!(
            parse_record_page_path(&path),
            Some(("website/redirects", "a/b c".to_owned(), "preview"))
        );
        assert_eq!(
            parse_record_page_path("posts/12/seo-preview"),
            Some(("posts", "12".to_owned(), "seo-preview"))
        );
        for path in ["seo-preview", "12/seo-preview", "posts//seo-preview", "posts/12/"] {
            assert_eq!(parse_record_page_path(path), None, "{path}");
        }
    }

    #[test]
    fn a_panel_keeps_sets_or_clears_a_pages_group() {
        assert_eq!(group(&PageOptions::new(), Some(&EVENTS)).as_deref(), Some("Events"));
        assert_eq!(
            group(&PageOptions::new().navigation_group(&EVENTS), None).as_deref(),
            Some("Events")
        );
        assert_eq!(
            group(&PageOptions::new().without_navigation_group(), Some(&EVENTS)),
            None
        );
    }
}
