use std::any::{Any, TypeId};
use std::future::Future;
use std::sync::Arc;

use laravel::auth::Access;
use laravel::http::Request;
use laravel::inertia::Props;
use laravel::routing::Router;

use crate::action::form_action::form_actions_problem;
use crate::action::{Input, PageActions};
use crate::activity_log::timeline::RunLabel;
use crate::cluster::ClusterInfo;
use crate::dashboard_layouts::{PlacedWidget, arrange};
use crate::form::options::{
    FieldOptions, OptionsQuery, form_option_labels, form_options, related_models, related_resources, unserved_choice,
};
use crate::form::state::{after_validation_problem, live_fields_problem};
use crate::form::{FileRules, Form, FormSpec, Operation};
use crate::form::{html_entry_problem, save_buttons_problem};
use crate::http::user_decisions::decided_once;
use crate::icon_nodes;
use crate::macro_support::hooked;
use crate::model_type::ModelType;
use crate::navigation::Badge;
use crate::page::{AnyPage, Navigation, PanelPage, navigation};
use crate::panel::{AbilityList, AnyPanel};
use crate::resource::BoxFuture;
use crate::schema::{self, Columns, Version};
use crate::widgets::{Location, WidgetConfiguration, Widgets, filters, hidden_by_default_problems, prop_name, props};
use crate::{Admin, PanelId, PolicyAbility};

/// A dashboard: widgets in a grid, which read the dashboard's filters, under the panel's layout, with
/// an item in the sidebar, a policy and actions in its header. A panel has as many as it needs, each
/// at its [`SLUG`](PanelPage::SLUG) under the panel, and the one whose slug is empty is its home page,
/// at the panel's own path, whose heading and sidebar item are the panel's own "Dashboard", translated,
/// unless its [`title`](PanelPage::title) says otherwise. A dashboard at a slug of its own has a title, which
/// its page and its sidebar item show, and its [`PanelPage`] sets its item as a custom page's does. It
/// joins a [`Cluster`](crate::Cluster) with its [`CLUSTER`](PanelPage::CLUSTER), as
/// `const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<AudienceCluster>());`, under the
/// cluster's path and in its sub-navigation.
///
/// ```ignore
/// #[derive(halogen::Input, Serialize, Deserialize)]
/// pub struct DashboardFilters {
///     pub from: Option<civil::Date>,
/// }
///
/// pub struct AdminDashboard;
///
/// impl PanelPage for AdminDashboard {
///     type User = User;
///     const SLUG: &'static str = "";
/// }
///
/// impl Dashboard for AdminDashboard {
///     type Filters = DashboardFilters;
///
///     fn filters(form: Form<DashboardFilters>) -> Form<DashboardFilters> {
///         form.components([DatePicker::new(DashboardFilters::from)])
///     }
///
///     fn widgets(widgets: Widgets<User, DashboardFilters>) -> Widgets<User, DashboardFilters> {
///         widgets.add::<PostsOverview>().add::<PostsChart>().add::<LatestPosts>()
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).dashboard::<AdminDashboard>()
/// ```
///
/// The filters' form is a schema page's form (see [`Page`](crate::Page)) of the `Filters` struct,
/// which derives [`Input`](crate::Input): the query string carries its values as `filters[from]`,
/// and every request validates them with the fields' rules, which fill in their defaults, before any
/// widget reads them. A request whose filters are invalid shows their errors, and its widgets read
/// the defaults. A relationship select among the filters offers the records of its related model's
/// resource, under that resource's query scope and policy, through the dashboard's own
/// `{dashboard}/fields/{field}/options`, and a select whose options follow another filter
/// ([`Select::options_with`](crate::form::Select::options_with)) loads them there too.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a dashboard",
    label = "no `impl halogen::Dashboard` for this type",
    note = "implement `PanelPage` with the dashboard's slug, and `Dashboard` with the widgets it lists in `fn widgets`"
)]
pub trait Dashboard: PanelPage {
    /// The filters that the widgets read: a struct that derives `halogen::Input`, or `()` for a
    /// dashboard without filters.
    type Filters: Input + Sync;

    /// The dashboard's type's name, such as `AudienceDashboard`, which names its own
    /// [`authorize`](Self::authorize) for the panel's [`abilities`](crate::AnyPanel::abilities) and
    /// its [`authorize_with`](crate::Panel::authorize_with) hooks: `AudienceDashboard::authorize`.
    /// Empty, by default, leaves the check unnamed, so that it runs as written.
    const OWNER: &'static str = "";

    /// Whether the browser remembers the filters that the user applied last, as a list remembers its
    /// query: a visit to the dashboard without filters in its query string, such as from the
    /// sidebar, returns to them, while one whose query string sets them shows those.
    const SHOULD_PERSIST_FILTERS: bool = false;

    /// Whether the filters open in a modal from the dashboard's header, which tells how many apply,
    /// rather than above the widgets.
    const HAS_FILTERS_IN_MODAL: bool = false;

    /// Whether the users arrange the dashboard's widgets, in a panel with
    /// [`dashboard_layouts`](crate::Panel::dashboard_layouts). `false` shows it to everyone as it is
    /// declared.
    const HAS_LAYOUTS: bool = true;

    /// Whether `user` may open the dashboard, usually through a policy method: everyone whom the panel
    /// lets in, unless implemented. A user it denies neither sees its item nor may open it, which is
    /// a `403` with the denial's message.
    fn authorize(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let _ = user;
        async { Ok(Access::allow()) }
    }

    /// The columns that the widgets lay out in. Unless set, the widgets of each row fill it: one to a
    /// row, two from 42rem and up to three from 64rem. `3.into()` sets as many of three as keep 14rem
    /// each (see [`Columns`]), and a [`Responsive`](crate::schema::Responsive) sets its own steps, as in
    /// `Responsive::new(1).from(ContainerSize::Xl3, 3).into()`.
    fn columns() -> Columns {
        schema::Responsive::default().into()
    }

    /// The form of the filters, built on `form`. None by default.
    fn filters(form: Form<Self::Filters>) -> Form<Self::Filters> {
        form
    }

    /// The widgets, in the order they show. The home dashboard shows the panel's widgets after these,
    /// those that [`Panel::widget`](crate::Panel::widget) adds, such as a plugin's, but the ones it
    /// lists itself or leaves out with [`Widgets::without`].
    fn widgets(widgets: Widgets<Self::User, Self::Filters>) -> Widgets<Self::User, Self::Filters>;

    /// The actions in the dashboard's header, built on `actions`: `actions.add::<RemoveBounced>()`,
    /// where `RemoveBounced` implements [`PageAction<Self>`](crate::action::PageAction), as a schema
    /// page's do. They run at `POST {dashboard}/actions/{action}` under the dashboard's `authorize` and
    /// the action's own. None by default.
    fn header_actions(actions: PageActions<Self>) -> PageActions<Self>
    where
        Self: Sized,
    {
        actions
    }

    /// The dashboard's absolute URL, which follows the panel's path, for a link such as a sidebar
    /// item's [`url_with`](crate::NavigationItem::url_with) or a notification's.
    ///
    /// # Errors
    ///
    /// Fails when no panel registers the dashboard.
    fn url() -> laravel::Result<String>
    where
        Self: Sized,
    {
        Self::url_in::<Admin>()
    }

    /// The dashboard's absolute URL in the panel `W`, which registers it at a slug of its own with
    /// [`Panel::dashboard`](crate::Panel::dashboard), as `AudienceDashboard::url_in::<Write>()`.
    ///
    /// # Errors
    ///
    /// Fails when the panel `W` doesn't register the dashboard.
    fn url_in<W: PanelId>() -> laravel::Result<String>
    where
        Self: Sized,
    {
        crate::http::dashboard_url::<Self, W>()
    }
}

pub(crate) trait AnyDashboard<U>: Send + Sync + 'static {
    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access>;

    fn props<'a>(&'a self, panel: &'a Arc<AnyPanel<U>>, user: &'a U, request: &'a Request) -> BoxFuture<'a, Props>;

    // What the sidebar calls the home dashboard, unless the catalog names it.
    fn home_label(&self) -> Option<String>;

    fn panel_widget_problems(&self, widgets: &[WidgetConfiguration<U>]) -> Vec<String>;

    fn layout_problems(&self, panel: &AnyPanel<U>) -> Vec<String>;

    fn layout_routes(&self, route: &mut Router);

    fn options<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        field: &'a str,
        query: OptionsQuery,
    ) -> BoxFuture<'a, FieldOptions>;
}

pub(crate) struct RegisteredDashboard<D: Dashboard> {
    path: String,
    routes: fn(&Self, &mut Router),
    layout_routes: fn(&Self, &mut Router),
    filters: FormSpec,
    widgets: Vec<WidgetConfiguration<D::User, D::Filters>>,
    without: Vec<&'static str>,
    actions: PageActions<D>,
}

impl<D: Dashboard> RegisteredDashboard<D> {
    pub(crate) fn new<I: PanelId>() -> Self {
        let (widgets, without) = D::widgets(Widgets::new()).into_parts();
        let path = match D::CLUSTER {
            Some(cluster) if !Self::is_home() => cluster.path(D::SLUG),
            _ => D::SLUG.to_owned(),
        };
        Self {
            path,
            routes: Self::add_routes::<I>,
            layout_routes: Self::add_layout_routes::<I>,
            filters: D::filters(Form::new()).into(),
            widgets,
            without,
            actions: D::header_actions(PageActions::new()),
        }
    }

    pub(crate) fn widgets(&self) -> &[WidgetConfiguration<D::User, D::Filters>] {
        &self.widgets
    }

    pub(crate) fn is_home() -> bool {
        D::SLUG.is_empty()
    }

    pub(crate) fn problems(&self, name: &str) -> Vec<String> {
        let mut problems = Vec::new();
        if let (true, Some(cluster)) = (Self::is_home(), D::CLUSTER) {
            problems.push(format!(
                "{name} is the home dashboard and joins the cluster `{}`, but the home dashboard lives at the \
                 panel's own path: give it a slug or leave the cluster",
                cluster.name(),
            ));
        }
        if !Self::is_home() && D::title().text().trim().is_empty() {
            problems.push(format!(
                "{name} is at `{}` and has no title, which its page and sidebar item show: give it a `title`",
                D::SLUG,
            ));
        }
        for widget in &self.widgets {
            if !widget.pages().is_empty() {
                problems.push(format!(
                    "{name}'s widget `{}` is placed on a resource's page with `on`, but a dashboard shows each of its \
                     widgets: leave `on` to a resource's header and footer widgets",
                    widget.name(),
                ));
            }
        }
        if let Err(error) = self.filters.check(&[]) {
            problems.push(self.filters.problem(&format!("{name}'s filters"), &error));
        }
        for field in self.filters.fields() {
            if let Some(need) = unserved_choice(field) {
                problems.push(
                    field
                        .site()
                        .of(format!("{name}'s filters can't have `{}`: {need}", field.name())),
                );
            }
        }
        problems.extend(live_fields_problem(&self.filters, &format!("{name}'s filters")));
        problems.extend(after_validation_problem(&self.filters, &format!("{name}'s filters")));
        problems.extend(form_actions_problem(&self.filters, &format!("{name}'s filters")));
        problems.extend(save_buttons_problem(&self.filters, &format!("{name}'s filters")));
        problems.extend(html_entry_problem(&self.filters, &format!("{name}'s filters")));
        problems
    }

    pub(crate) fn schema(&self) -> schema::Dashboard {
        let form = self.filters.to_schema();
        schema::Dashboard {
            v: Version,
            title: D::title().text(),
            url: String::new(),
            columns: D::columns().into_responsive(),
            filters: (!form.components.is_empty()).then_some(form),
            persist_filters: D::SHOULD_PERSIST_FILTERS,
            filters_in_modal: D::HAS_FILTERS_IN_MODAL,
            header_actions: self.actions.to_schema(),
            widgets: Vec::new(),
            layout: None,
        }
    }

    // The path below the panel, by which a layout is kept.
    pub(crate) fn path(&self) -> &str {
        &self.path
    }

    fn added_widgets<'a>(
        &'a self,
        panel: &'a AnyPanel<D::User>,
    ) -> impl Iterator<Item = &'a WidgetConfiguration<D::User>> {
        panel
            .widgets
            .iter()
            .filter(move |widget| Self::is_home() && self.shows_panel_widget(widget))
    }

    // Every widget that the dashboard shows or offers, whoever may see it.
    pub(crate) fn declared_layout(&self, panel: &AnyPanel<D::User>) -> Vec<PlacedWidget> {
        let own = self
            .widgets
            .iter()
            .map(|widget| (widget.name(), widget.is_hidden_by_default()));
        let added = self
            .added_widgets(panel)
            .map(|widget| (widget.name(), widget.is_hidden_by_default()));
        own.chain(added)
            .map(|(name, hidden)| PlacedWidget {
                hidden,
                ..PlacedWidget::new(name)
            })
            .collect()
    }

    pub(crate) async fn denied_widgets<'a>(
        &'a self,
        panel: &'a AnyPanel<D::User>,
        user: &D::User,
    ) -> laravel::Result<Vec<&'a str>> {
        let mut denied = Vec::new();
        for widget in &self.widgets {
            if !widget.can_view(panel, user).await? {
                denied.push(widget.name());
            }
        }
        for widget in self.added_widgets(panel) {
            if !widget.can_view(panel, user).await? {
                denied.push(widget.name());
            }
        }
        Ok(denied)
    }

    fn shows_panel_widget(&self, widget: &WidgetConfiguration<D::User>) -> bool {
        !self.without.contains(&widget.name()) && self.widgets.iter().all(|own| own.name() != widget.name())
    }
}

pub(crate) fn authorize<D: Dashboard>(user: &D::User) -> BoxFuture<'_, Access> {
    let check = hooked(
        PolicyAbility::authorize(D::OWNER, false),
        Some(user),
        Box::pin(D::authorize(user)),
    );
    Box::pin(decided_once(TypeId::of::<D>(), "authorize", Some(user), check))
}

impl<D: Dashboard> AnyDashboard<D::User> for RegisteredDashboard<D> {
    fn authorize<'a>(&'a self, user: &'a D::User) -> BoxFuture<'a, Access> {
        authorize::<D>(user)
    }

    fn props<'a>(
        &'a self,
        panel: &'a Arc<AnyPanel<D::User>>,
        user: &'a D::User,
        request: &'a Request,
    ) -> BoxFuture<'a, Props> {
        Box::pin(async move {
            let related = related_resources(panel, &self.filters);
            let query_string = request.uri().query().unwrap_or_default();
            let filters = filters::validate(&self.filters, user, &related, query_string).await?;
            let (mut widgets, mut props) = props(
                panel,
                user,
                &self.widgets,
                Arc::new(filters.filters),
                (Location::Dashboard, None),
                request,
            )
            .await?;
            if Self::is_home() {
                let added: Vec<WidgetConfiguration<D::User>> = self.added_widgets(panel).cloned().collect();
                let (schemas, data) =
                    crate::widgets::props(panel, user, &added, Arc::new(()), (Location::Dashboard, None), request)
                        .await?;
                widgets.extend(schemas);
                props = props.into_iter().chain(data).collect();
            }
            let mut schema = self.schema();
            schema.url = format!("{}{}", panel.base_path(), page_path(&self.path));
            if let Some(store) = panel.features.dashboard_layouts.as_deref().filter(|_| D::HAS_LAYOUTS) {
                let stored = store.layout(user, &panel.user_rows_scope(), &self.path).await?;
                let url = format!("{}/layout", schema.url);
                let (shown, layout) = arrange(&self.declared_layout(panel), stored.as_deref(), &widgets, url);
                let offered: Vec<String> = layout.hidden.iter().map(|widget| prop_name(&widget.name)).collect();
                props = props.into_iter().filter(|(name, _)| !offered.contains(name)).collect();
                widgets = shown;
                schema.layout = Some(layout);
            }
            if schema.title.is_empty() {
                schema.title = panel.trans("pages.dashboard.title", &[]);
            }
            if let Some(cluster) = D::CLUSTER.filter(|_| !Self::is_home()) {
                props.extend(crate::cluster::page_props(panel, user, cluster, &self.path, &schema.title).await?);
            }
            if schema.filters.is_some() {
                schema.filters = Some(self.filters.schema_for(user).await?.0);
                props.insert(
                    "optionLabels",
                    form_option_labels(Some(panel), user, &self.filters, &filters.values, Operation::Create).await?,
                );
            }
            let header = self.actions.header_for(user).await?;
            schema.header_actions = header.actions;
            schema.widgets = widgets;
            let cluster = D::CLUSTER.filter(|_| !Self::is_home());
            props.insert(
                "iconNodes",
                icon_nodes::prop(
                    icon_nodes::of(&(&schema, &header.states)),
                    crate::cluster::icon_nodes(panel, user, cluster, &self.path),
                ),
            );
            props.insert("dashboard", schema);
            props.insert("actionStates", header.states);
            props.extend(header.badges.prop());
            props.insert("filters", filters.values);
            props.insert("filterErrors", filters.errors);
            Ok(props)
        })
    }

    fn home_label(&self) -> Option<String> {
        Some(D::navigation_label().text()).filter(|label| !label.is_empty())
    }

    fn panel_widget_problems(&self, widgets: &[WidgetConfiguration<D::User>]) -> Vec<String> {
        let name = crate::boot::short_name::<D>();
        let mut problems = Vec::new();
        for widget in widgets {
            if let Some(own) = self
                .widgets
                .iter()
                .find(|own| own.name() == widget.name() && own.type_name() != widget.type_name())
            {
                problems.push(format!(
                    "{name}'s widget `{}` and the panel's `{}` share the name `{}`, whose data one prop of the \
                     dashboard would hold: declare another for one of them with `#[widget(name = \"..\")]`",
                    own.type_name(),
                    widget.type_name(),
                    widget.name(),
                ));
            }
        }
        for left_out in &self.without {
            if widgets.iter().all(|widget| widget.name() != *left_out) {
                problems.push(format!(
                    "{name} leaves out the widget `{left_out}`, which the panel doesn't add: drop the `without`"
                ));
            }
        }
        problems
    }

    fn layout_problems(&self, panel: &AnyPanel<D::User>) -> Vec<String> {
        const PLACE: &str = "a dashboard with layouts, in a panel with `dashboard_layouts`";
        if D::HAS_LAYOUTS && panel.features.dashboard_layouts.is_some() {
            return Vec::new();
        }
        let name = crate::boot::short_name::<D>();
        let mut problems = hidden_by_default_problems(name, &self.widgets, PLACE);
        problems.extend(hidden_by_default_problems(name, self.added_widgets(panel), PLACE));
        problems
    }

    fn layout_routes(&self, route: &mut Router) {
        if D::HAS_LAYOUTS {
            (self.layout_routes)(self, route);
        }
    }

    fn options<'a>(
        &'a self,
        panel: &'a AnyPanel<D::User>,
        user: &'a D::User,
        field: &'a str,
        query: OptionsQuery,
    ) -> BoxFuture<'a, FieldOptions> {
        Box::pin(async move {
            let (_, access) = self.filters.schema_for(user).await?;
            form_options(panel, user, &self.filters, (&access, Operation::Create), field, query).await
        })
    }
}

impl<D: Dashboard> AnyPage<D::User> for RegisteredDashboard<D> {
    fn page_type(&self) -> TypeId {
        TypeId::of::<D>()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn slug(&self) -> &str {
        &self.path
    }

    fn read_labels(&self) {
        drop(self.schema());
    }

    fn navigation(&self) -> Option<Navigation> {
        // The home dashboard is the panel's own Dashboard item.
        navigation::<D>().filter(|_| !Self::is_home())
    }

    fn navigation_badge<'a>(&'a self, _user: &'a D::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        None
    }

    fn can_access<'a>(&'a self, user: &'a D::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(authorize::<D>(user).await?.allowed()) })
    }

    fn authorize<'a>(&'a self, user: &'a D::User) -> BoxFuture<'a, Access> {
        authorize::<D>(user)
    }

    fn ability(&self) -> Option<PolicyAbility> {
        PolicyAbility::authorize(D::OWNER, false)
    }

    fn abilities<'p>(&'p self, list: &mut AbilityList<'p, D::User>) {
        list.own("", self.ability(), TypeId::of::<D>(), move |user| self.can_access(user));
        self.filters.list_abilities(list);
        for widget in &self.widgets {
            widget.list_abilities(list);
        }
        self.actions.list_abilities(list);
        for (_, form) in self.actions.modal_forms() {
            form.list_abilities(list);
        }
    }

    fn title(&self) -> String {
        D::title().text()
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
        user: &'a D::User,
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
        user: &'a D::User,
        action: Option<&'a str>,
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        Box::pin(async move {
            D::authorize(user).await?.authorize()?;
            // The filters upload nothing: only the header actions' modals do.
            let action = action.ok_or_else(|| laravel::abort(404))?;
            let form = self.actions.form(user, action).await?;
            form.upload_rules(user, path, Operation::Create).await
        })
    }

    fn related_models(&self) -> Vec<(&'static str, ModelType)> {
        related_models(&self.filters)
    }

    fn modal_forms(&self) -> Vec<(&str, &FormSpec)> {
        self.actions.modal_forms()
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        D::CLUSTER
    }

    fn as_dashboard(&self) -> Option<&dyn AnyDashboard<D::User>> {
        Some(self)
    }

    fn routes(&self, route: &mut Router) {
        (self.routes)(self, route);
    }
}

impl<D: Dashboard> RegisteredDashboard<D> {
    fn add_routes<I: PanelId>(&self, route: &mut Router) {
        crate::http::routes::dashboard_routes::<D, I>(route, &page_path(&self.path), Self::is_home());
    }

    fn add_layout_routes<I: PanelId>(&self, route: &mut Router) {
        crate::http::routes::dashboard_layout_routes::<D, I>(route, &page_path(&self.path));
    }
}

fn page_path(path: &str) -> String {
    match path {
        "" => String::new(),
        path => format!("/{path}"),
    }
}

pub(crate) fn find<D: Dashboard>(panel: &AnyPanel<D::User>) -> laravel::Result<&RegisteredDashboard<D>> {
    panel
        .pages
        .iter()
        .find(|page| page.page_type() == TypeId::of::<D>())
        .and_then(|page| page.as_any().downcast_ref())
        .ok_or_else(|| laravel::abort(404))
}
