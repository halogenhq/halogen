use std::any::{Any, TypeId};
use std::future::Future;

use laravel::auth::{Access, Authenticated};
use laravel::http::{Query, QueryInput, Request};
use laravel::inertia::{self, props};
use laravel::prelude::Inject;
use laravel::routing::Router;
use laravel::url::{self, RouteParam};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::handler::{PageHandlers, Run};
use super::params;
use crate::action::PageActions;
use crate::activity_log::timeline::RunLabel;
use crate::cluster::ClusterInfo;
use crate::form::{FileRules, FormSpec, Operation, takes_uploads};
use crate::http::user_decisions::decided_once;
use crate::i18n::Label;
use crate::icon_nodes;
use crate::macro_support::hooked;
use crate::navigation::Badge;
use crate::page::{AnyPage, Navigation, PageOptions, PanelPage, navigation};
use crate::panel::AbilityList;
use crate::render_hook;
use crate::resource::BoxFuture;
use crate::schema::{self, Width};
use crate::{Admin, Panel, PanelId};

/// A page of the panel that a page component of the host's asset module renders, inside the
/// panel's layout, with the props that [`props`](Self::props) gives it. The component receives
/// them as `props`, beside the page's `title`, and the shared props through `usePage()`. The page's
/// user, slug, cluster, title and sidebar item are its [`PanelPage`]'s, as a dashboard's are:
///
/// ```ignore
/// pub struct ReportsPage;
///
/// impl PanelPage for ReportsPage {
///     type User = User;
///     const SLUG: &'static str = "reports";
///
///     fn title() -> Label {
///         "Reports".into()
///     }
/// }
///
/// impl CustomPage for ReportsPage {
///     type Props = ReportsProps;
///     type Query = ();
///
///     const COMPONENT: &'static str = "Reports";
///
///     fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
///         Ability::check(AdminPolicy::view_reports, Some(user), ())
///     }
///
///     async fn props(_user: &User, _query: ()) -> laravel::Result<ReportsProps> {
///         Ok(ReportsProps { posts: Post::query().count().await? })
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).custom_page::<ReportsPage>()
/// ```
///
/// A visit to the page swaps only the content: the sidebar stays mounted, as between Halogen's
/// own pages. A schema page, which needs no Node, is a [`Page`](crate::Page).
///
/// The page's [`Query`](Self::Query) reads its parameters from the query string, such as the month
/// that a calendar shows, and its `props` are a partial prop: the component reloads them alone for
/// other parameters with `router.reload({ only: ['props'], data: { month } })`. Its
/// [`PageHandler`](super::PageHandler)s take typed `POST`s at `{panel}/{slug}/{handler}`, as when the
/// user drags a meetup to another day, and its [`url`](Self::url) is its typed URL.
///
/// A segment of its slug after the first may be a parameter, as in `providers/{id}`, whose value
/// [`param`](super::param) reads. Such a page has no item in the sidebar, other pages link to it with
/// [`url_to`](Self::url_to), and its breadcrumbs start with the page at `providers`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a custom page",
    label = "no `impl halogen::custom::CustomPage` for this type",
    note = "implement `PanelPage` with the page's user, slug and title, and `CustomPage` with the name of the \
            component that the asset module registers"
)]
pub trait CustomPage: PanelPage {
    /// What the page component receives as `props`.
    type Props: Serialize + Send;

    /// What [`props`](Self::props) receives of the request: `()` for nothing, `laravel::http::Query<T>` of a
    /// `#[laravel::query]` struct for the query string, whose fields with a fallback fall back to it when the query
    /// string leaves them out or holds what they can't read, or a type of your own that implements [`PageQuery`].
    type Query: PageQuery;

    /// The name that the asset module registers the page component under, as in
    /// `registerHalogenPage('Reports', ..)`.
    const COMPONENT: &'static str;

    /// How wide the page's content is at most, or the panel's
    /// [`max_content_width`](crate::Panel::max_content_width).
    const MAX_CONTENT_WIDTH: Option<Width> = None;

    /// Whether the page needs the tenant's subscription, `Some(true)`, or stays open under the panel's
    /// [`requires_tenant_subscription`](crate::Panel::requires_tenant_subscription), `Some(false)`.
    /// None follows the panel.
    const REQUIRES_TENANT_SUBSCRIPTION: Option<bool> = None;

    /// The page's type's name, such as `CalendarPage`, which names its own
    /// [`authorize`](Self::authorize) for the panel's [`abilities`](crate::AnyPanel::abilities) and
    /// its [`authorize_with`](crate::Panel::authorize_with) hooks: `CalendarPage::authorize`. Empty,
    /// by default, leaves the check unnamed, so that it runs as written.
    const OWNER: &'static str = "";

    /// Whether `user` may open the page, usually through a policy method. A user it denies neither
    /// sees the page's item nor may open the page, which is a `403` with the denial's message.
    fn authorize(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// What the page component receives for `user` and the page's `query`.
    fn props(user: &Self::User, query: Self::Query) -> impl Future<Output = laravel::Result<Self::Props>> + Send;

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

    /// The actions in the page's header, built on `actions`: `actions.add::<ExportCalendar>()`, where
    /// `ExportCalendar` implements [`PageAction<Self>`](crate::action::PageAction), as a schema
    /// [`Page`](crate::Page)'s do. None by default.
    ///
    /// The panel draws them in the page's header, whatever renders its content, and runs them at
    /// `POST {panel}/{slug}/actions/{action}` under the page's `authorize` and the action's own.
    fn header_actions(actions: PageActions<Self>) -> PageActions<Self>
    where
        Self: Sized,
    {
        actions
    }

    /// The page's typed `POST` handlers, built on `handlers`: `handlers.add::<MoveMeetup>()`, where
    /// `MoveMeetup` implements [`PageHandler<Self>`](super::PageHandler). None by default.
    fn handlers(handlers: PageHandlers<Self>) -> PageHandlers<Self>
    where
        Self: Sized,
    {
        handlers
    }

    /// The page's absolute URL, which follows the panel's path.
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

    /// The page's absolute URL with the values of its slug's parameters, as
    /// `ProviderPage::url_to([("id", provider.id)])` for a page at `providers/{id}`.
    ///
    /// # Errors
    ///
    /// Fails when no panel registers the page, and when a parameter has no value.
    fn url_to(params: impl IntoIterator<Item = (&'static str, impl RouteParam)>) -> laravel::Result<String>
    where
        Self: Sized,
    {
        Self::url_to_in::<Admin>(params)
    }

    /// The page's absolute URL in the panel `W`, which registers it at a slug of its own with
    /// [`Panel::custom_page_with`](crate::Panel::custom_page_with), as `CalendarPage::url_in::<Write>()`.
    ///
    /// # Errors
    ///
    /// Fails when the panel `W` doesn't register the page.
    fn url_in<W: PanelId>() -> laravel::Result<String>
    where
        Self: Sized,
    {
        url::route(show::<Self, W>, crate::tenancy::route_params_in::<W>())
    }

    /// The page's absolute URL in the panel `W`, as [`url_to`](Self::url_to) is in the admin panel.
    ///
    /// # Errors
    ///
    /// Fails when the panel `W` doesn't register the page, and when a parameter has no value.
    fn url_to_in<W: PanelId>(
        params: impl IntoIterator<Item = (&'static str, impl RouteParam)>,
    ) -> laravel::Result<String>
    where
        Self: Sized,
    {
        let params = params.into_iter().map(|(name, value)| (name, value.to_route_param()));
        let params: Vec<_> = crate::tenancy::route_params_in::<W>()
            .into_iter()
            .chain(params)
            .collect();
        url::route(show::<Self, W>, params)
    }
}

/// What a [`CustomPage`]'s [`props`](CustomPage::props) read of the request: its query string, or its session and
/// headers in an implementation of the application's own.
pub trait PageQuery: Send + Sized + 'static {
    /// Reads `request` before the page's props, which load after the panel's middleware has ended.
    fn read(request: &Request) -> impl Future<Output = laravel::Result<Self>> + Send;
}

impl PageQuery for () {
    async fn read(_request: &Request) -> laravel::Result<Self> {
        Ok(())
    }
}

impl<T: DeserializeOwned + QueryInput + Send + 'static> PageQuery for Query<T> {
    async fn read(request: &Request) -> laravel::Result<Self> {
        Ok(Self(request.query::<T>().await?))
    }
}

pub(crate) struct RegisteredPage<P: CustomPage> {
    path: String,
    options: PageOptions<P::User>,
    routes: fn(&Self, &mut Router),
    actions: PageActions<P>,
    handlers: PageHandlers<P>,
}

impl<P: CustomPage> RegisteredPage<P> {
    pub(crate) fn new<I: PanelId>(options: PageOptions<P::User>) -> Self {
        Self {
            path: options.path(P::SLUG, P::CLUSTER),
            options,
            routes: Self::add_routes::<I>,
            actions: P::header_actions(PageActions::new()),
            handlers: P::handlers(PageHandlers::new()),
        }
    }

    fn add_routes<I: PanelId>(&self, route: &mut Router) {
        let path = format!("/{}", self.path);
        crate::http::routes::custom_page_routes::<P, I>(route, &path, !self.handlers.is_empty());
    }

    pub(crate) fn header_actions_schema(&self) -> Vec<schema::ActionItem> {
        self.actions.to_schema()
    }

    pub(super) fn handler(&self, name: &str) -> Option<Run<P::User>> {
        self.handlers.find(name)
    }

    fn title(&self) -> Label {
        self.options.title_or(P::title)
    }

    pub(crate) fn problems(&self, name: &str) -> Vec<String> {
        if !params::has_params(&self.path) {
            return Vec::new();
        }
        let mut problems = params::slug_problems(name, &self.path);
        let own = match AnyPage::cluster(self) {
            Some(cluster) => self.path.strip_prefix(&cluster.path("")).unwrap_or(&self.path),
            None => &self.path,
        };
        if own.starts_with('{') {
            problems.push(format!(
                "{name}'s slug `{own}` starts with a parameter, which would take the place of the paths beside it: start \
                 it with a fixed segment, as in `providers/{{id}}`"
            ));
        }
        let navigation = navigation::<P>().map(|navigation| self.options.navigation(navigation));
        let has_item = self.options.has_badge()
            || navigation.is_some_and(|item| {
                item.icon.is_some()
                    || item.active_icon.is_some()
                    || item.group.is_some()
                    || item.sort.is_some()
                    || item.parent.is_some()
            });
        if has_item {
            problems.push(format!(
                "{name}'s slug `{}` has a parameter, which an item in the sidebar has no value for: leave out its icon, \
                 group, sort, parent and badge",
                self.path,
            ));
        }
        for action in self.declared_actions().into_iter().filter(|action| action.queued) {
            problems.push(format!(
                "{name}'s action `{}` runs on the queue, whose jobs have no address to read the page's parameters from: \
                 drop its `queued()`",
                action.name,
            ));
        }
        for (action, _) in self
            .actions
            .modal_forms()
            .into_iter()
            .filter(|(_, form)| takes_uploads(form))
        {
            problems.push(format!(
                "{name}'s action `{action}` uploads files in its modal, which name a page and none of its parameters: \
                 drop its file fields"
            ));
        }
        problems
    }
}

pub(super) fn authorize<P: CustomPage>(user: &P::User) -> BoxFuture<'_, Access> {
    let check = hooked(
        crate::PolicyAbility::authorize(P::OWNER, false),
        Some(user),
        Box::pin(P::authorize(user)),
    );
    Box::pin(decided_once(TypeId::of::<P>(), "authorize", Some(user), check))
}

impl<P: CustomPage> AnyPage<P::User> for RegisteredPage<P> {
    fn page_type(&self) -> TypeId {
        TypeId::of::<P>()
    }

    fn ability(&self) -> Option<crate::PolicyAbility> {
        crate::PolicyAbility::authorize(P::OWNER, false)
    }

    fn abilities<'p>(&'p self, list: &mut AbilityList<'p, P::User>) {
        list.own("", self.ability(), TypeId::of::<P>(), move |user| self.can_access(user));
        self.handlers.list_abilities(list);
        self.actions.list_abilities(list);
        for (_, form) in self.actions.modal_forms() {
            form.list_abilities(list);
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn slug(&self) -> &str {
        &self.path
    }

    fn read_labels(&self) {
        P::title().text();
        drop(self.header_actions_schema());
    }

    fn navigation(&self) -> Option<Navigation> {
        navigation::<P>()
            .filter(|_| !params::has_params(&self.path))
            .map(|navigation| self.options.navigation(navigation))
    }

    fn navigation_badge<'a>(&'a self, user: &'a P::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        self.options
            .badge(user)
            .or_else(|| P::navigation_badge(user).map(|badge| Box::pin(badge) as BoxFuture<'a, Option<Badge>>))
    }

    fn can_access<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(authorize::<P>(user).await?.allowed()) })
    }

    fn requires_tenant_subscription(&self) -> Option<bool> {
        P::REQUIRES_TENANT_SUBSCRIPTION
    }

    fn authorize<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Access> {
        Box::pin(authorize::<P>(user))
    }

    fn title(&self) -> String {
        self.options.title_or(P::title).text()
    }

    fn action_labels(&self) -> Vec<(String, RunLabel)> {
        self.actions.labels()
    }

    fn header_actions(&self) -> &dyn Any {
        &self.actions
    }

    fn declared_actions(&self) -> Vec<crate::schema::Action> {
        crate::action::queued::declared_actions(&[self.actions.to_schema()])
    }

    fn run_header_action<'a>(
        &'a self,
        user: &'a P::User,
        action: &'a str,
        input: serde_json::Map<String, serde_json::Value>,
        transactions: bool,
    ) -> BoxFuture<'a, crate::ActionResult> {
        Box::pin(self.actions.run(
            user,
            self.slug(),
            action,
            crate::action::run::RunInput::new(input),
            transactions,
        ))
    }

    fn upload_rules<'a>(
        &'a self,
        user: &'a P::User,
        action: Option<&'a str>,
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        Box::pin(async move {
            authorize::<P>(user).await?.authorize()?;
            // A custom page has no form of its own: only its header actions' modals upload.
            let action = action.ok_or_else(|| laravel::abort(404))?;
            let form = self.actions.form(user, action).await?;
            form.upload_rules(user, path, Operation::Create).await
        })
    }

    fn modal_forms(&self) -> Vec<(&str, &FormSpec)> {
        self.actions.modal_forms()
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        self.options.cluster_or(P::CLUSTER)
    }

    fn routes(&self, route: &mut Router) {
        (self.routes)(self, route);
    }
}

/// A custom page, `GET {panel}/{slug}`, under the page's policy: its component with its title, its
/// content's width, the actions in its header that the user may see, as `headerActions`, and the
/// props that the page gives the user for the query string's parameters, which a partial reload of
/// `props` asks for alone. A page of a cluster starts its breadcrumbs with the cluster's and shows
/// the cluster's sub-navigation, and one whose slug has parameters shows the pages before each.
pub async fn show<P: CustomPage, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    request: Request,
) -> laravel::Result<inertia::Page> {
    authorize::<P>(&user).await?.authorize()?;
    let (page, actions) = panel.find_page_actions::<P>()?;
    let title = page
        .as_any()
        .downcast_ref::<RegisteredPage<P>>()
        .map_or_else(P::title, RegisteredPage::title)
        .text();
    let item = params::fixed_path(page.slug());
    let cluster = match page.cluster() {
        Some(cluster) => Some(crate::cluster::page_props(panel.shared(), &user, cluster, item, &title).await?),
        None => None,
    };
    let before = params::breadcrumbs(panel.shared(), &user, page.slug()).await?;
    let breadcrumbs: Option<Vec<schema::Breadcrumb>> = (!before.is_empty()).then(|| {
        let cluster = page.cluster().map(|cluster| cluster.breadcrumb(panel.shared()));
        let own = schema::Breadcrumb {
            title: title.clone(),
            url: None,
        };
        cluster.into_iter().chain(before).chain([own]).collect()
    });
    let header = actions.header_for(&user).await?;
    let query = P::Query::read(&request).await?;
    let icon_nodes = icon_nodes::prop(
        icon_nodes::of(&(&header.actions, &header.states)),
        crate::cluster::icon_nodes(panel.shared(), &user, page.cluster(), item),
    );
    let mut props = props! {
        title => title,
        maxContentWidth => P::MAX_CONTENT_WIDTH,
        headerActions => header.actions,
        actionStates => header.states,
        iconNodes => icon_nodes,
        props => inertia::lazy(async move || P::props(&user, query).await),
    };
    props.extend(header.badges.prop());
    props.extend(cluster.into_iter().flatten());
    if let Some(breadcrumbs) = breadcrumbs {
        props.insert("breadcrumbs", breadcrumbs);
    }
    render_hook::enter(P::COMPONENT);
    Ok(inertia::render(P::COMPONENT, props).without_ssr())
}
