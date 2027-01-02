use std::any::TypeId;
use std::borrow::Cow;
use std::sync::Arc;

use laravel::str::Str;

use super::any_panel::morph_models;
use super::auth::Profile;
use super::{AnyPanel, HomeUrl, Panel};
use crate::action::AnyPanelAction;
use crate::action::run::RunInput;
use crate::boot::short_name;
use crate::cluster::{self, ClusterInfo, RegisteredCluster};
use crate::custom::{CustomPage, RegisteredPage};
use crate::dashboard::{AnyDashboard, Dashboard, RegisteredDashboard};
use crate::form::options::{related_models, selects};
use crate::form::{FormSpec, item_form_fields};
use crate::model_type::ModelType;
use crate::page::{AnyPage, Page, PageOptions, PanelPage, Registered, SubPage};
use crate::panel_id::PanelId;
use crate::records::ExposedAction;
use crate::resource::engine::relations::RelatedPeek;
use crate::resource::{BoxFuture, RecordOptions, Resource};
use crate::resource_url::RedirectPage;
use crate::schema::Icon;
use crate::site::within;
use crate::widgets::{Widget, WidgetOptions, Widgets};
use crate::{ActionResult, PanelUser};

#[derive(Clone, Copy)]
pub(crate) struct Writes {
    pub(crate) database_transactions: bool,
    pub(crate) create_page_redirect: RedirectPage,
    pub(crate) edit_page_redirect: RedirectPage,
}

impl Default for Writes {
    fn default() -> Self {
        Self {
            database_transactions: false,
            create_page_redirect: RedirectPage::Edit,
            edit_page_redirect: RedirectPage::Edit,
        }
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Wraps each write in a database transaction on the model's connection: the policy check,
    /// the validation, the resource's `before_*` and `after_*` hooks, and the write with the
    /// model's hooks, so that an error in any of them, such as a failing `after_save`, rolls the
    /// write back. A resource overrides it with `#[halogen::resource(.., database_transactions = false)]`.
    ///
    /// A model event's listeners still run after the commit, unless marked `#[listener(at_dispatch)]`.
    ///
    /// An update that carries the edit page's version runs in a transaction either way, since the
    /// version check locks the row until the write ends.
    pub fn database_transactions(mut self) -> Self {
        self.writes.database_transactions = true;
        self
    }

    /// Where every resource's create page goes once it creates a record: its edit page unless set,
    /// as in `resource_create_page_redirect(RedirectPage::Index)`. A page that the user may not open
    /// falls back to the edit page, then the View page, then the list. A resource's own
    /// `create_page_redirect` hook overrides it, and "Create and add another" returns to the create
    /// page.
    pub fn resource_create_page_redirect(mut self, page: RedirectPage) -> Self {
        self.checks.sets("resource_create_page_redirect");
        self.writes.create_page_redirect = page;
        self
    }

    /// Where every resource's edit page goes once it saves, as
    /// [`resource_create_page_redirect`](Self::resource_create_page_redirect) sets the create page's.
    /// A resource's own `edit_page_redirect` hook overrides it.
    pub fn resource_edit_page_redirect(mut self, page: RedirectPage) -> Self {
        self.checks.sets("resource_edit_page_redirect");
        self.writes.edit_page_redirect = page;
        self
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Adds the resource `R`, which `#[halogen::resource]` declares, as the panel adds its pages,
    /// dashboard and plugins: `.resource::<PostResource>()`.
    ///
    /// The panel fails to boot, with a report of every problem, when one of the resource's labels is
    /// empty: its navigation label, or the label of a form field or entry, a column, a filter or an
    /// action. Assistive technology names a control by its label, so a control without one can't be
    /// told apart. And when a relationship select of an action's modal relates to a model that the
    /// panel has no resource of; when its slug is another resource's or a page's, or one of the
    /// panel's own paths, such as `login` or `verify-email`, whose routes would shadow it; and when
    /// building it found a problem, such as a form field it can't save.
    ///
    /// A resource that joins a [`Cluster`](crate::Cluster) brings the cluster along: its item in the
    /// navigation, its page at its path, which leads to its first member that the user may open, and
    /// its sub-navigation on its members' pages. The panel fails to boot when two clusters share a
    /// slug, and when a nested resource joins one.
    pub fn resource<R: Resource<U> + Default + 'static>(self) -> Self {
        self.configured_resource(R::default())
    }

    /// Adds to each of the panel's resources, its plugins' among them, what `add` builds on the
    /// [`ResourceAdditions`](crate::resource::ResourceAdditions) it is handed for the resource's
    /// [`ResourceIdentity`](crate::ResourceIdentity): header, record and bulk actions typed by the
    /// panel's user, columns and filters, as a plugin adds its "Pin" to every list, and as Filament's
    /// `Table::configureUsing` pushes them. The host opens resources to AI with it too
    /// ([`ResourceAdditions::open_to_ai`](crate::resource::ResourceAdditions::open_to_ai)):
    ///
    /// ```ignore
    /// panel.resources_with(|resource, additions| match resource.slug() {
    ///     "staff" => additions,
    ///     _ => additions.add_record_action::<Pin>().add_column(PanelColumn::new("pinned", pinned)),
    /// })
    /// ```
    ///
    /// It runs once, as the panel boots, after the plugins registered, so it reaches their
    /// resources too. Each resource's policy still decides: an action shows to a user, on a record,
    /// only when the ability that it names allows them, and its run checks it again. The added
    /// actions, columns and filters follow the resource's own, and the boot fails on a name that the
    /// resource's own actions, columns or filters use.
    pub fn resources_with(
        mut self,
        add: impl Fn(
            &dyn crate::ResourceIdentity<U>,
            crate::resource::ResourceAdditions<U>,
        ) -> crate::resource::ResourceAdditions<U>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        let plugin = self.checks.plugin_id();
        self.resources_with.push(crate::resource::ResourcesWith {
            plugin,
            add: Arc::new(add),
        });
        self
    }

    /// Adds `resource`, a resource built with a [`ResourceConfiguration`](crate::ResourceConfiguration),
    /// as `.configured_resource(PostResource::with_configuration(Shelf::Archived))` adds the posts
    /// again, under the slug, labels, query scope and create page that the configuration gives them,
    /// beside those that [`resource`](Self::resource) adds with the configuration's `Default`. Each
    /// registration has its own pages, navigation item and URLs, which the resource's
    /// `configured_url(&Shelf::Archived, page)` links to. The first registration of a type stands for
    /// it where the type names it: a navigation item of
    /// [`NavigationItem::resource`](crate::NavigationItem::resource), a relationship, and the global
    /// search, which searches its records once.
    ///
    /// The panel fails to boot as with [`resource`](Self::resource), and when the configuration's
    /// slug is another registration's or isn't in kebab case.
    pub fn configured_resource<R: Resource<U> + 'static>(mut self, resource: R) -> Self {
        self.checks.resource(short_name::<R>(), &resource);
        // The first registration of a type stands for it, as `NavigationItem::resource::<R>()` names it.
        self.resource_slugs
            .entry(TypeId::of::<R>())
            .or_insert_with(|| resource.identity().slug().to_owned());
        if let Some(cluster) = resource.identity().cluster() {
            self.join_cluster(cluster);
        }
        self.resources.push(Arc::new(resource));
        self
    }

    fn join_cluster(&mut self, cluster: ClusterInfo) {
        let known = self
            .pages
            .iter()
            .any(|page| page.as_cluster().is_some_and(|known| known.slug == cluster.slug));
        if !known {
            self.checks.cluster(&cluster);
            self.bind(format!("the cluster `{}`", cluster.slug));
            self.pages.push(Arc::new(RegisteredCluster::<U>::new::<I>(cluster)));
        }
    }

    /// Adds the schema page `P`, which `#[halogen::page]` declares, at its slug under the panel, with
    /// an item in the sidebar unless it opts out.
    ///
    /// The panel fails to boot when its title or the label of a field or entry of its form, or of a
    /// header action or its modal's fields, is empty, when its form can't be submitted (see
    /// [`Page`]), and when its slug is a resource's or another page's, or one of the panel's own
    /// paths, such as `login` or `verify-email`.
    pub fn page<P: Page<User = U>>(self) -> Self {
        self.page_with::<P>(|page| page)
    }

    /// Adds the schema page `P` as [`page`](Self::page) does, shown as `configure` sets for this
    /// panel: its slug, and its sidebar item's label, group, sort and badge (see [`PageOptions`]).
    /// One page type registers in several panels this way, each with its own slug and item, and its
    /// form, actions and access check the same in each; [`Page::url_in`] links to it in each panel.
    ///
    /// ```ignore
    /// Panel::new(PortalPolicy::view_portal)
    ///     .id::<Write>()
    ///     .page_with::<SettingsPage>(|page| page.slug("preferences").navigation_label("Preferences"))
    /// ```
    pub fn page_with<P: Page<User = U>>(mut self, configure: impl FnOnce(PageOptions<U>) -> PageOptions<U>) -> Self {
        let page = Registered::<P>::new::<I>(configure(PageOptions::new()));
        if let Some(problem) = cluster::group_problem(&page, "page", short_name::<P>()) {
            self.checks.problem(problem);
        }
        self.checks.page(&page);
        if let Some(cluster) = page.cluster() {
            self.join_cluster(cluster);
        }
        self.bind(format!("the page `{}`", short_name::<P>()));
        self.pages.push(Arc::new(page));
        self.page_actions.push(PageActionRunner::of::<P>());
        self
    }

    /// Adds the schema page `P` as the user's profile, such as the one that
    /// `make:halogen-page EditProfile --profile` writes: at its slug under the panel, as
    /// [`page`](Self::page) adds it, but first in the user menu instead of in the sidebar, with its
    /// navigation label and icon, or [`Icon::CircleUser`]. Below its form, the page offers to change
    /// the user's password, which asks for the current one and logs the user out of their other
    /// sessions.
    ///
    /// With [`email_verification`](Self::email_verification), a save that leaves the user's email
    /// unverified, such as a new address, sends the address a link at once and leads to the prompt.
    ///
    /// The panel fails to boot as with [`page`](Self::page).
    pub fn profile<P: Page<User = U>>(mut self) -> Self {
        self.checks.sets("profile");
        self = self.page::<P>();
        self.auth.profile = Some(Profile {
            page: TypeId::of::<P>(),
            label: P::navigation_label,
            icon: P::NAVIGATION_ICON.unwrap_or(Icon::CircleUser),
        });
        self
    }

    /// Adds the custom page `P`, which a page component of an [`asset_module`](Self::asset_module)
    /// renders, at its slug under the panel, with an item in the sidebar unless it opts out. A page
    /// that joins a [`Cluster`](crate::Cluster) brings the cluster along, as a resource does.
    ///
    /// The panel fails to boot when its title or component is empty, when its component is in
    /// Halogen's own `Halogen/` namespace, when the label of a header action or its modal's fields is
    /// empty, and when its slug is a resource's or another page's, or one of the panel's own paths,
    /// such as `login` or `verify-email`. A page whose slug has parameters, as in `providers/{id}`,
    /// can't be under a resource's path, share an address with another page, have an item in the
    /// sidebar or an action that uploads files or runs on the queue.
    pub fn custom_page<P: CustomPage<User = U>>(self) -> Self {
        self.custom_page_with::<P>(|page| page)
    }

    /// Adds the custom page `P` as [`custom_page`](Self::custom_page) does, shown as `configure`
    /// sets for this panel: its slug, and its sidebar item's label, group, sort and badge (see
    /// [`PageOptions`]). One page type registers in several panels this way, each with its own slug
    /// and item, its props, actions and access check the same in each;
    /// [`CustomPage::url_in`](crate::custom::CustomPage::url_in) links to it in each panel.
    ///
    /// ```ignore
    /// Panel::new(PortalPolicy::view_portal)
    ///     .id::<Write>()
    ///     .custom_page_with::<CalendarPage>(|page| page.navigation_label("Meetups").navigation_sort(1))
    /// ```
    pub fn custom_page_with<P: CustomPage<User = U>>(
        mut self,
        configure: impl FnOnce(PageOptions<U>) -> PageOptions<U>,
    ) -> Self {
        let page = RegisteredPage::<P>::new::<I>(configure(PageOptions::new()));
        if let Some(problem) = cluster::group_problem(&page, "page", short_name::<P>()) {
            self.checks.problem(problem);
        }
        self.checks.custom_page(&page);
        if let Some(cluster) = page.cluster() {
            self.join_cluster(cluster);
        }
        self.bind(format!("the page `{}`", short_name::<P>()));
        // The API, the MCP server and the assistant run an action by its name alone, with no address for its parameters.
        if !crate::custom::has_params(page.slug()) {
            self.page_actions.push(PageActionRunner::of::<P>());
        }
        self.pages.push(Arc::new(page));
        self
    }

    /// Adds the dashboard `D`, its widgets, filters and header actions: at the panel's own path, its
    /// home page, when its slug is empty, or else at its slug under the panel, with an item in the
    /// sidebar unless it opts out. A panel has as many dashboards as it needs. A dashboard that joins a
    /// [`Cluster`](crate::Cluster) brings the cluster along, as a resource does.
    ///
    /// The panel fails to boot when the home dashboard joins a cluster, when two dashboards are its
    /// home page, when a dashboard's slug is a resource's or a page's, or one of the panel's own paths,
    /// when a dashboard at a slug of its own has no title or leaves out one of the panel's
    /// [`widget`](Self::widget)s, which only the home dashboard shows, when a widget of its is placed
    /// with `on`, which only a resource's widget is, when the label of a field of its filters or of a
    /// header action is empty, when its filters' form can't be validated, and when a relationship
    /// select among its filters relates to a model that the panel has no resource for (see
    /// [`Dashboard`]).
    ///
    /// # Panics
    ///
    /// When it lists a widget twice.
    pub fn dashboard<D: Dashboard<User = U>>(mut self) -> Self {
        let dashboard = Arc::new(RegisteredDashboard::<D>::new::<I>());
        if let Some(problem) = cluster::group_problem(&*dashboard, "dashboard", short_name::<D>()) {
            self.checks.problem(problem);
        }
        self.checks.dashboard(&*dashboard);
        if let Some(cluster) = D::CLUSTER {
            self.join_cluster(cluster);
        }
        self.bind(format!("the dashboard `{}`", short_name::<D>()));
        if RegisteredDashboard::<D>::is_home() && self.dashboard.is_none() {
            self.dashboard = Some(Arc::clone(&dashboard) as Arc<dyn AnyDashboard<U>>);
        }
        self.pages.push(dashboard);
        self.page_actions.push(PageActionRunner::of::<D>());
        self
    }

    /// Sends the user who opens the panel's own path to `url`, such as another site's address, and
    /// makes the panel's logo lead there, as Filament's `homeUrl`, for a panel without a home
    /// dashboard: the sidebar has no Dashboard item then. A page of the panel's own is a typed URL,
    /// which [`home_url_with`](Self::home_url_with) takes. The panel fails to boot when a dashboard
    /// is its home page.
    pub fn home_url(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("home_url");
        self.home_url = Some(HomeUrl::Url(url.into()));
        self
    }

    /// Sends the user who opens the panel's own path, or its tenant's home in a panel with
    /// [`tenant`](Self::tenant)s, to the URL that `url` gives for them, and makes the panel's logo lead
    /// there, as [`home_url`](Self::home_url) does. The URL is typed, such as a resource's list, and
    /// follows the request's tenant:
    ///
    /// ```ignore
    /// Panel::new(PortalPolicy::view_portal)
    ///     .id::<Write>()
    ///     .tenant::<Publication>()
    ///     .home_url_with(|_user: &User| DraftResource::url_in::<Write>(ResourcePage::Index))
    /// ```
    pub fn home_url_with<F>(mut self, url: F) -> Self
    where
        F: Fn(&U) -> laravel::Result<String> + Send + Sync + 'static,
    {
        self.checks.sets("home_url");
        self.home_url = Some(HomeUrl::Callback(Arc::new(url)));
        self
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Adds the widget `W` to the panel's home dashboard, after the dashboard's own widgets, as
    /// Filament's `$panel->widgets()`: how a plugin brings its widget to the host's dashboard, as in
    /// `.widget::<Uptime<User>>()`. The panel's widgets read no dashboard's filters, so `W`'s
    /// `Filters` is `()`. The home dashboard leaves out a widget that it lists itself, and one that
    /// it leaves out with [`Widgets::without`](crate::widgets::Widgets::without); a panel without a
    /// home dashboard shows none.
    ///
    /// The panel fails to boot when it adds `W` twice, when the home dashboard has another widget of
    /// `W`'s name, and when `W`'s custom component isn't in an asset module that the panel loads.
    pub fn widget<W: Widget<User = U, Filters = ()>>(self) -> Self {
        self.widget_with::<W>(|widget| widget)
    }

    /// Adds the widget `W` to the panel's home dashboard as `configure` sets its options, as
    /// [`Widgets::add_with`](crate::widgets::Widgets::add_with) does:
    /// `.widget_with::<Uptime<User>>(|widget| widget.visible_for(AdminPolicy::view_health))`. The
    /// panel fails to boot as with [`widget`](Self::widget), and when `configure` places the widget
    /// on a resource's page with `on`.
    pub fn widget_with<W: Widget<User = U, Filters = ()>>(
        mut self,
        configure: impl FnOnce(WidgetOptions<U>) -> WidgetOptions<U>,
    ) -> Self {
        if self.widgets.iter().any(|widget| widget.name() == W::NAME) {
            self.checks.problem(format!(
                "it adds the widget `{}` twice, or two widgets of that name: add each once, and declare another \
                 name for one of two with `#[widget(name = \"..\")]`",
                W::NAME,
            ));
            return self;
        }
        let widget = Widgets::<U>::new().add_with::<W>(configure).into_vec().remove(0);
        self.checks.panel_widget(&widget);
        self.widgets.push(widget);
        self
    }
}

pub(crate) struct PageActionRunner<U> {
    pub(crate) page: TypeId,
    pub(crate) names: fn(&AnyPanel<U>) -> Vec<String>,
    pub(crate) run: RunPageAction<U>,
    pub(crate) exposed: ExposePageAction<U>,
}

pub(crate) type RunPageAction<U> = for<'a> fn(&'a AnyPanel<U>, &'a U, &'a str, RunInput) -> BoxFuture<'a, ActionResult>;

pub(crate) type ExposePageAction<U> = for<'a> fn(&'a AnyPanel<U>, &'a U, &'a str) -> BoxFuture<'a, ExposedAction>;

impl<U> Clone for PageActionRunner<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U> Copy for PageActionRunner<U> {}

impl<U: PanelUser> PageActionRunner<U> {
    fn of<P: PanelPage<User = U>>() -> Self {
        Self {
            page: TypeId::of::<P>(),
            names: names::<P>,
            run: run::<P>,
            exposed: exposed::<P>,
        }
    }
}

fn names<P: PanelPage>(panel: &AnyPanel<P::User>) -> Vec<String> {
    let Ok((_, actions)) = panel.find_page_actions::<P>() else {
        return Vec::new();
    };
    actions
        .to_schema()
        .iter()
        .flat_map(crate::schema::ActionItem::actions)
        .map(|action| action.name.clone())
        .collect()
}

fn exposed<'a, P: PanelPage>(
    panel: &'a AnyPanel<P::User>,
    user: &'a P::User,
    name: &'a str,
) -> BoxFuture<'a, ExposedAction> {
    Box::pin(async move {
        let (page, actions) = panel.find_page_actions::<P>()?;
        page.authorize(user).await?.authorize()?;
        actions.exposed(user, name).await
    })
}

fn run<'a, P: PanelPage>(
    panel: &'a AnyPanel<P::User>,
    user: &'a P::User,
    name: &'a str,
    input: RunInput,
) -> BoxFuture<'a, ActionResult> {
    Box::pin(async move {
        let (page, actions) = panel.find_page_actions::<P>()?;
        page.authorize(user).await?.authorize()?;
        let transactions = panel.writes.database_transactions;
        actions.run(user, page.slug(), name, input, transactions).await
    })
}

fn dashboard_layout_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    panel
        .pages
        .iter()
        .filter_map(|page| page.as_dashboard())
        .flat_map(|dashboard| dashboard.layout_problems(panel))
        .collect()
}

pub(crate) fn problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    // The Activity page's route, which the panel registers before its resources'.
    let activity = panel
        .features
        .activity_log
        .as_ref()
        .and_then(|log| log.page.as_ref())
        .map(|_| "activity");
    let own: Vec<&str> = ["login", "forgot-password", "reset-password", "register"]
        .into_iter()
        .chain(activity)
        .collect();
    problems.extend(panel.checks.slug_problems(&own));
    problems.extend(crate::custom::address_problems(panel));
    if let Some(dashboard) = &panel.dashboard {
        problems.extend(dashboard.panel_widget_problems(&panel.widgets));
    }
    problems.extend(dashboard_layout_problems(panel));
    if panel.dashboard.is_some() && panel.home_url.is_some() {
        problems.push(
            "it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard \
             a slug, or drop the `home_url`"
                .to_owned(),
        );
    }
    let own = panel.actions.iter().map(|action| &**action);
    problems.extend(unrelated_panel_modals(panel, "the panel", own));
    problems.extend(unrelated_panel_modals(
        panel,
        "the user menu",
        panel.user_menu_actions(),
    ));
    problems.extend(unrelated_panel_modals(
        panel,
        "the tenant menu",
        panel.tenant_menu_actions(),
    ));
    for hosted in panel
        .auth
        .multi_factor_authentication
        .iter()
        .flat_map(|factors| &factors.hosted)
    {
        let owner = format!("the multi-factor provider `{}`", hosted.provider.id());
        problems.extend(unrelated_panel_modals(panel, &owner, hosted.actions.iter()));
    }
    for page in &panel.pages {
        for (field, model) in page.related_models() {
            if panel.resource_of(model).is_none() {
                problems.push(format!(
                    "the `{}` page's `{field}` relates to `{}`, which the panel has no resource for: {}, whose query \
                     scope and policy bound the records it offers",
                    page.slug(),
                    model.name(),
                    with_resource_of(panel, model),
                ));
            }
        }
        problems.extend(unrelated_modals(
            panel,
            &format!("the `{}` page", page.slug()),
            &page.modal_forms(),
        ));
        if page
            .table_model()
            .is_some_and(|model| panel.resource_of(model).is_none())
        {
            problems.push(format!(
                "the `{}` page's table lists the records of a model that the panel has no resource for: add \
                 that model's resource, whose table and policy the page's table follows",
                page.slug(),
            ));
        }
    }
    for resource in &panel.resources {
        for page in resource.navigation().sub_navigation() {
            let SubPage::Page(page) = page.kind() else {
                continue;
            };
            for (field, model) in page.related_models() {
                if panel.resource_of(model).is_none() {
                    problems.push(format!(
                        "the `{}` resource's record page `{}`'s `{field}` relates to `{}`, which the panel has no \
                         resource for: {}, whose query scope and policy bound the records it offers",
                        resource.identity().slug(),
                        page.slug(),
                        model.name(),
                        with_resource_of(panel, model),
                    ));
                }
            }
        }
    }
    for resource in &panel.resources {
        let owner = format!("the `{}` resource", resource.identity().slug());
        problems.extend(unlinked(panel, &owner, resource.schema().related_links()));
        problems.extend(unpeekable(panel, &owner, resource.schema().peeks()));
        for lens in resource.navigation().lenses() {
            if let Some(shown) = resource.lens(lens.name()) {
                problems.extend(unlinked(panel, &lens.owner(&owner), shown.schema().related_links()));
                problems.extend(unpeekable(panel, &lens.owner(&owner), shown.schema().peeks()));
                problems.extend(unrelated_filters(
                    panel,
                    &lens.owner(&owner),
                    &shown.schema().filter_forms(),
                ));
            }
        }
        let items = item_form_fields(resource.schema().form_fields());
        let item_morphs = items
            .iter()
            .filter(|(_, field)| field.morph().is_some())
            .flat_map(|(_, field)| field.related_models());
        for (field, model) in resource
            .schema()
            .relationships()
            .into_iter()
            .chain(morph_models(&**resource))
            .chain(item_morphs)
        {
            if panel.resource_of(model).is_none() {
                problems.push(format!(
                    "the `{}` resource's `{field}` relates to `{}`, which the panel has no resource for: {}, whose \
                     query scope and policy bound the records it offers and writes",
                    resource.identity().slug(),
                    model.name(),
                    with_resource_of(panel, model),
                ));
            }
        }
        problems.extend(unrelated_modals(panel, &owner, &resource.actions().modal_forms()));
        problems.extend(unrelated_filters(panel, &owner, &resource.schema().filter_forms()));
        problems.extend(unsaved_creates(panel, &owner, selects(resource.schema().form_fields())));
        problems.extend(unsaved_modal_creates(panel, &owner, &resource.actions().modal_forms()));
        for manager in resource.schema().relation_managers() {
            let manager = manager.manager();
            problems.extend_from_slice(manager.problems());
            match panel.resource_of(manager.related_model()) {
                None => problems.push(format!(
                    "the `{}` resource's relation manager of `{}` manages records of `{}`, which the panel has no \
                     resource for: {}, whose query scope and policy the manager's records keep to",
                    resource.identity().slug(),
                    manager.relationship(),
                    manager.related_model().name(),
                    with_resource_of(panel, manager.related_model()),
                )),
                Some(related)
                    if manager.lists_nested_resource()
                        && related.identity().parent_model() != Some(manager.owner_model()) =>
                {
                    problems.push(format!(
                        "the `{}` resource's relation manager of `{}` lists a nested resource, but the panel's \
                             resource of its records, `{}`, isn't nested under it: register the nested resource as \
                             the panel's one resource of its model",
                        resource.identity().slug(),
                        manager.relationship(),
                        related.identity().slug(),
                    ))
                }
                Some(_) => {}
            }
            let owner = format!("{owner}'s relation manager of `{}`", manager.relationship());
            problems.extend(unrelated_modals(panel, &owner, &manager.modal_forms()));
            let selects = manager.form().into_iter().flat_map(|form| selects(form.fields()));
            problems.extend(unsaved_creates(panel, &owner, selects));
            problems.extend(unsaved_modal_creates(panel, &owner, &manager.modal_forms()));
            problems.extend(unrelated_filters(panel, &owner, &manager.filter_forms()));
            problems.extend(unlinked(panel, &owner, manager.related_links()));
            problems.extend(unpeekable(panel, &owner, manager.peeks()));
        }
    }
    problems
}

// The command boots the panel too, which the declaration that needs the resource stops.
fn with_resource_of<U>(panel: &AnyPanel<U>, model: ModelType) -> String {
    format!(
        "take it out, run `{}` and put it back beside that resource",
        command(panel, model)
    )
}

fn command<U>(panel: &AnyPanel<U>, model: ModelType) -> String {
    let command = format!("laravel make:halogen-resource {}", model.name());
    match panel.id() {
        "admin" => command,
        id => format!("{command} --panel {}", id.studly()),
    }
}

fn unrelated_panel_modals<'a, U: PanelUser>(
    panel: &AnyPanel<U>,
    owner: &str,
    actions: impl Iterator<Item = &'a AnyPanelAction<U>>,
) -> Vec<String> {
    let forms: Vec<_> = actions.filter_map(AnyPanelAction::modal_form).collect();
    unrelated_modals(panel, owner, &forms)
}

fn unrelated_modals<U: PanelUser>(panel: &AnyPanel<U>, owner: &str, forms: &[(&str, &FormSpec)]) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    for (action, form) in forms {
        for (field, model) in related_models(form) {
            if panel.resource_of(model).is_some() {
                continue;
            }
            let problem = format!(
                "{owner}'s action `{action}` relates its `{field}` to `{}`, which the panel has no resource for: {}, \
                 whose query scope and policy bound the records it offers",
                model.name(),
                with_resource_of(panel, model),
            );
            // An action in several places is one problem.
            if !problems.contains(&problem) {
                problems.push(problem);
            }
        }
    }
    problems
}

// The forms of their own that `selects` creates records through, which only the related resource saves.
fn unsaved_creates<'a, U: PanelUser>(
    panel: &AnyPanel<U>,
    owner: &str,
    selects: impl Iterator<Item = (String, &'a RecordOptions)>,
) -> Vec<String> {
    let mut problems = Vec::new();
    for (field, options) in selects {
        let (Some(form), Some(related)) = (
            options.create_form(),
            options.model().and_then(|model| panel.resource_of(model)),
        ) else {
            continue;
        };
        for problem in related.schema().create_option_form_problems(&form) {
            problems.push(within(&problem, |problem| {
                format!(
                    "{owner}'s `{field}` creates a record through a form that the `{}` resource can't save: {problem}",
                    related.identity().slug(),
                )
            }));
        }
    }
    problems
}

fn unsaved_modal_creates<U: PanelUser>(panel: &AnyPanel<U>, owner: &str, forms: &[(&str, &FormSpec)]) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    for (action, form) in forms {
        let owner = format!("{owner}'s action `{action}`");
        for problem in unsaved_creates(panel, &owner, selects(form.fields())) {
            // An action in several places is one problem.
            if !problems.contains(&problem) {
                problems.push(problem);
            }
        }
    }
    problems
}

fn unrelated_filters<U: PanelUser>(panel: &AnyPanel<U>, owner: &str, forms: &[(&str, &FormSpec)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (filter, form) in forms {
        for (field, model) in related_models(form) {
            if panel.resource_of(model).is_none() {
                problems.push(format!(
                    "{owner}'s filter `{filter}` relates its `{field}` to `{}`, which the panel has no resource for: {}, \
                     whose query scope and policy bound the records it offers",
                    model.name(),
                    with_resource_of(panel, model),
                ));
            }
        }
    }
    problems
}

fn unpeekable<U: PanelUser>(panel: &AnyPanel<U>, owner: &str, peeks: Vec<RelatedPeek<'_>>) -> Vec<String> {
    let mut problems = Vec::new();
    for RelatedPeek {
        name,
        relates_one,
        model,
        peek,
    } in peeks
    {
        let cannot = format!("{owner} can't peek at the related record of `{name}`");
        if !relates_one {
            problems.push(format!(
                "{cannot}: its relation relates several records. Peek from a relation to one record, or drop the peek"
            ));
            continue;
        }
        let related = panel.unnested_resource_of(model);
        let shown = related.and_then(|related| Some((related, related.schema().infolist()?)));
        let Some((related, infolist)) = shown.filter(|(related, _)| related.authorization().has_view_page()) else {
            problems.push(format!(
                "{cannot}: the panel has no resource for `{}` with an infolist, or only one nested under a parent record. \
                 Add an `infolist()` to the model's resource, whose entries the peek shows, or drop the peek. `{}` \
                 writes the resource, once the peek is out",
                model.name(),
                command(panel, model),
            ));
            continue;
        };
        let found = peek.problems(model.into(), related.identity().slug(), infolist);
        problems.extend(
            found
                .into_iter()
                .map(|problem| within(&problem, |problem| format!("{cannot}: {problem}"))),
        );
    }
    problems
}

fn unlinked<U: PanelUser>(panel: &AnyPanel<U>, owner: &str, links: Vec<(&'static str, ModelType)>) -> Vec<String> {
    links
        .into_iter()
        .filter(|(_, model)| panel.unnested_resource_of(*model).is_none())
        .map(|(column, model)| {
            format!(
                "{owner} can't link `{column}` to its related record: the panel has no resource for `{}`, or only one \
                 nested under a parent record. Drop `url_to_related()`, and add it back once `{}` wrote the resource, \
                 whose policy decides the page that the cell opens",
                model.name(),
                command(panel, model),
            )
        })
        .collect()
}
