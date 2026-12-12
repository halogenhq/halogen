//! Dashboards: pages of widgets, which read the typed filters that each dashboard's form sets.

use std::any::{Any, TypeId};
use std::future::Future;
use std::sync::Arc;

use laravel::auth::Access;
use laravel::inertia::Props;
use laravel::routing::Router;
use serde_json::Value;

use crate::PanelId;
use crate::action::form_action::form_actions_problem;
use crate::action::{Input, PageActions};
use crate::cluster::ClusterInfo;
use crate::form::state::{after_validation_problem, live_fields_problem};
use crate::form::{FileRules, Form};
use crate::http::handlers::{dashboard as handlers, page_action_runs};
use crate::http::precognition::HandlePrecognitiveRequests;
use crate::navigation::{Badge, NavigationParent};
use crate::options::HasLabel;
use crate::page::{AnyPage, Navigation, PanelPage};
use crate::panel::AnyPanel;
use crate::resource::{BoxFuture, RecordOptions, Resource};
use crate::schema::props::{OptionLabel, OptionLabels};
use crate::schema::{self, Columns, Icon, SelectOption, Version};
use crate::widgets::{Location, WidgetConfiguration, Widgets, filters, props};

/// A dashboard: widgets in a grid, which read the dashboard's filters, under the panel's layout, with
/// an item in the sidebar, a policy and actions in its header. A panel has as many as it needs, each
/// at its [`SLUG`](PanelPage::SLUG) under the panel, and the one whose slug is empty is its home page,
/// at the panel's own path. A dashboard at a slug of its own joins a [`Cluster`](crate::Cluster) with
/// its [`CLUSTER`](PanelPage::CLUSTER), as `const CLUSTER: Option<ClusterInfo> =
/// Some(ClusterInfo::of::<AudienceCluster>());`, under the cluster's path and in its sub-navigation.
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
///         form.components((DatePicker::new(DashboardFilters::from),))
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

    /// The dashboard's heading and the title of its browser tab: the panel's own "Dashboard",
    /// translated, unless set. A dashboard at a slug of its own needs one, which its sidebar item shows.
    const TITLE: Option<&'static str> = None;

    /// The label of its sidebar item, its title unless set. The home dashboard is the panel's own
    /// Dashboard item.
    const NAVIGATION_LABEL: Option<&'static str> = None;

    /// The icon of its sidebar item, if any.
    const NAVIGATION_ICON: Option<Icon> = None;

    /// The [`NavigationGroup`](crate::NavigationGroup) of its item, such as `Some(&Desk::Audience)`, a
    /// value of the host's type of groups, which [`HasLabel`] names.
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> = None;

    /// Its item's place in its group, lowest first.
    const NAVIGATION_SORT: Option<i32> = None;

    /// The resource or the page whose item its item nests under, such as
    /// `Some(NavigationParent::of::<SubscriberResource>())`.
    const NAVIGATION_PARENT_ITEM: Option<NavigationParent> = None;

    /// The icon in place of its item's icon while the dashboard is open.
    const NAVIGATION_ACTIVE_ICON: Option<Icon> = None;

    /// Whether the sidebar has an item for the dashboard, when it isn't the home dashboard.
    const SHOULD_REGISTER_NAVIGATION: bool = true;

    /// Whether the browser remembers the filters that the user applied last, as a list remembers its
    /// query: a visit to the dashboard without filters in its query string, such as from the
    /// sidebar, returns to them, while one whose query string sets them shows those.
    const SHOULD_PERSIST_FILTERS: bool = false;

    /// Whether the filters open in a modal from the dashboard's header, which tells how many apply,
    /// rather than above the widgets.
    const HAS_FILTERS_IN_MODAL: bool = false;

    /// Whether `user` may open the dashboard, usually through a policy method: everyone whom the panel
    /// lets in, unless implemented. A user it denies neither sees its item nor may open it, which is
    /// a `403` with the denial's message.
    fn authorize(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let _ = user;
        async { Ok(Access::allow()) }
    }

    /// The columns that the widgets lay out in: unless set, two, which sit side by side once each
    /// keeps 14rem in the dashboard's width (see [`Columns`]). A dashboard that wants other steps
    /// returns them as a [`Responsive`](crate::schema::Responsive), as in
    /// `Responsive::new(1).at(ContainerSize::Xl3, 3).into()`.
    fn columns() -> Columns {
        2.into()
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
}

/// A dashboard that [`Panel::dashboard`](crate::Panel::dashboard) registered, with its type erased.
pub(crate) trait AnyDashboard<U>: Send + Sync + 'static {
    /// Whether `user` may open the dashboard, with the denial's message.
    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access>;

    /// The props of the dashboard for `user` at `query_string`: its schema, its filters' values,
    /// errors and chosen records' labels, and its widgets' data.
    fn props<'a>(&'a self, panel: &'a AnyPanel<U>, user: &'a U, query_string: &'a str) -> BoxFuture<'a, Props>;

    /// What keeps the panel's `widgets`, which the home dashboard shows after its own, from showing
    /// on it: one that shares a name with another of the dashboard's own, and a widget that the
    /// dashboard leaves out and the panel doesn't add.
    fn panel_widget_problems(&self, widgets: &[WidgetConfiguration<U>]) -> Vec<String>;

    /// The options of the filter `field` for `user`: a relationship select's records that `search`
    /// finds, or the options of a select that follows another filter for `parent`.
    fn options<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        field: &'a str,
        search: Option<&'a str>,
        parent: Value,
    ) -> BoxFuture<'a, Vec<SelectOption>>;
}

pub(crate) struct RegisteredDashboard<D: Dashboard> {
    /// The dashboard's path under the panel, after its cluster's when it joins one: empty for the
    /// home dashboard.
    path: String,
    /// Adds its routes, as the panel's handlers that it was registered with.
    routes: fn(&Self, &mut Router),
    filters: Form<D::Filters>,
    widgets: Vec<WidgetConfiguration<D::User, D::Filters>>,
    /// The names of the panel's widgets that it leaves out.
    without: Vec<&'static str>,
    actions: PageActions<D>,
}

impl<D: Dashboard> RegisteredDashboard<D> {
    /// Builds the dashboard's filters form, its widgets and its header actions, for the panel `I`.
    pub(crate) fn new<I: PanelId>() -> Self {
        let (widgets, without) = D::widgets(Widgets::new()).into_parts();
        let path = match D::CLUSTER {
            Some(cluster) if !Self::is_home() => cluster.path(D::SLUG),
            _ => D::SLUG.to_owned(),
        };
        Self {
            path,
            routes: Self::add_routes::<I>,
            filters: D::filters(Form::new()),
            widgets,
            without,
            actions: D::header_actions(PageActions::new()),
        }
    }

    /// The dashboard's widgets, in order.
    pub(crate) fn widgets(&self) -> &[WidgetConfiguration<D::User, D::Filters>] {
        &self.widgets
    }

    /// Whether the dashboard is the panel's home page, at the panel's own path.
    pub(crate) fn is_home() -> bool {
        D::SLUG.is_empty()
    }

    /// What keeps the dashboard from booting, each naming the dashboard `name`: the home dashboard in
    /// a cluster, whose path is the panel's own, a dashboard at a slug of its own without a title, or
    /// that leaves out the panel's widgets, which only the home dashboard shows, a widget placed on a
    /// resource's page, or filters whose fields read one another in a cycle, or need what only a
    /// resource has: a `unique` rule, which needs a table, a relationship select whose related model
    /// the builder can't tell, or an `after_state_updated`, which only a resource's form runs.
    pub(crate) fn problems(&self, name: &str) -> Vec<String> {
        let mut problems = Vec::new();
        if let (true, Some(cluster)) = (Self::is_home(), D::CLUSTER) {
            problems.push(format!(
                "{name} is the home dashboard and joins the cluster `{}`, but the home dashboard lives at the \
                 panel's own path: give it a slug or leave the cluster",
                cluster.name(),
            ));
        }
        if !Self::is_home() && D::TITLE.is_none_or(|title| title.trim().is_empty()) {
            problems.push(format!(
                "{name} is at `{}` and has no title, which its page and sidebar item show: give it a `TITLE`",
                D::SLUG,
            ));
        }
        if !Self::is_home() && !self.without.is_empty() {
            problems.push(format!(
                "{name} leaves out the panel's widget `{}` with `without`, but only the home dashboard shows the \
                 panel's widgets: drop the `without`",
                self.without.join("`, `"),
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
            problems.push(format!("{name}'s filters: {error}"));
        }
        for field in self.filters.fields() {
            let need = if field.is_unique() {
                "a `unique` rule needs a table"
            } else if field.relationship().is_some_and(|options| options.model().is_none()) {
                "its related model is unknown, so no resource can serve its options"
            } else {
                continue;
            };
            problems.push(format!("{name}'s filters can't have `{}`: {need}", field.name()));
        }
        problems.extend(live_fields_problem(&self.filters, &format!("{name}'s filters")));
        problems.extend(after_validation_problem(&self.filters, &format!("{name}'s filters")));
        problems.extend(form_actions_problem(&self.filters, &format!("{name}'s filters")));
        problems
    }

    /// The dashboard's schema, with every field of its filters and every header action.
    pub(crate) fn schema(&self) -> schema::Dashboard {
        let form = self.filters.to_schema();
        schema::Dashboard {
            v: Version,
            title: D::TITLE.unwrap_or_default().into(),
            url: String::new(),
            columns: D::columns().into_responsive(),
            filters: (!form.components.is_empty()).then_some(form),
            persist_filters: D::SHOULD_PERSIST_FILTERS,
            filters_in_modal: D::HAS_FILTERS_IN_MODAL,
            header_actions: self.actions.to_schema(),
            widgets: Vec::new(),
        }
    }

    /// Whether the home dashboard shows the panel's `widget` after its own: one that it neither lists
    /// itself nor leaves out.
    fn shows_panel_widget(&self, widget: &WidgetConfiguration<D::User>) -> bool {
        !self.without.contains(&widget.name()) && self.widgets.iter().all(|own| own.name() != widget.name())
    }

    /// The panel's resources of the related models of the filters' relationship selects, by field.
    fn related<'a>(&self, panel: &'a AnyPanel<D::User>) -> Vec<(&'static str, &'a dyn Resource<D::User>)> {
        self.filters
            .fields()
            .filter_map(|field| {
                let model = field.relationship()?.model()?;
                Some((field.name(), &**panel.resource_of(model)?))
            })
            .collect()
    }

    /// The labels of the records that the filters' relationship selects hold in `values`, among those
    /// that each offers `user`.
    async fn option_labels(
        &self,
        panel: &AnyPanel<D::User>,
        user: &D::User,
        values: &serde_json::Map<String, Value>,
    ) -> laravel::Result<OptionLabels> {
        let mut labels = OptionLabels::default();
        for (name, related) in self.related(panel) {
            let (Some(options), Some(value)) = (
                self.filters
                    .fields()
                    .find(|field| field.name() == name)
                    .and_then(|field| field.relationship()),
                values.get(name).filter(|value| !value.is_null()),
            ) else {
                continue;
            };
            if !related.authorization().can_view_any(Some(user)).await? {
                continue;
            }
            let label = match value {
                Value::Array(keys) => OptionLabel::Options(
                    related
                        .reads()
                        .record_options_for(user, options, keys)
                        .await?
                        .into_iter()
                        .flatten()
                        .collect(),
                ),
                key => match related
                    .reads()
                    .record_options_for(user, options, std::slice::from_ref(key))
                    .await?
                    .into_iter()
                    .flatten()
                    .next()
                {
                    Some(option) => OptionLabel::Label(option.label),
                    None => continue,
                },
            };
            labels.0.insert(name.to_owned(), label);
        }
        Ok(labels)
    }
}

impl<D: Dashboard> AnyDashboard<D::User> for RegisteredDashboard<D> {
    fn authorize<'a>(&'a self, user: &'a D::User) -> BoxFuture<'a, Access> {
        Box::pin(D::authorize(user))
    }

    fn props<'a>(
        &'a self,
        panel: &'a AnyPanel<D::User>,
        user: &'a D::User,
        query_string: &'a str,
    ) -> BoxFuture<'a, Props> {
        Box::pin(async move {
            let related = self.related(panel);
            let filters = filters::validate(&self.filters, user, &related, query_string).await?;
            let (mut widgets, mut props) = props(
                panel,
                user,
                &self.widgets,
                Arc::new(filters.filters),
                Location::Dashboard,
                query_string,
            )
            .await?;
            if Self::is_home() {
                let added: Vec<WidgetConfiguration<D::User>> = panel
                    .widgets
                    .iter()
                    .filter(|widget| self.shows_panel_widget(widget))
                    .cloned()
                    .collect();
                let (schemas, data) =
                    crate::widgets::props(panel, user, &added, Arc::new(()), Location::Dashboard, query_string).await?;
                widgets.extend(schemas);
                props = props.into_iter().chain(data).collect();
            }
            let mut schema = self.schema();
            schema.url = format!("{}{}", panel.base_path(), page_path(&self.path));
            if schema.title.is_empty() {
                schema.title = panel.trans("pages.dashboard.title", &[]);
            }
            if let Some(cluster) = D::CLUSTER.filter(|_| !Self::is_home()) {
                props.extend(crate::cluster::page_props(
                    panel,
                    user,
                    cluster,
                    &self.path,
                    &schema.title,
                ));
            }
            if schema.filters.is_some() {
                schema.filters = Some(self.filters.schema_for(user).await?.0);
                props.insert("optionLabels", self.option_labels(panel, user, &filters.values).await?);
            }
            let header = self.actions.header_for(user).await?;
            schema.header_actions = header.actions;
            schema.widgets = widgets;
            props.insert("dashboard", schema);
            props.insert("actionStates", header.states);
            props.insert("filters", filters.values);
            props.insert("filterErrors", filters.errors);
            Ok(props)
        })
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

    fn options<'a>(
        &'a self,
        panel: &'a AnyPanel<D::User>,
        user: &'a D::User,
        field: &'a str,
        search: Option<&'a str>,
        parent: Value,
    ) -> BoxFuture<'a, Vec<SelectOption>> {
        Box::pin(async move {
            let (_, access) = self.filters.schema_for(user).await?;
            if access.is_hidden(field) || access.is_read_only(field) {
                return Err(laravel::abort(403));
            }
            let relationship = self
                .filters
                .fields()
                .find(|candidate| candidate.name() == field)
                .and_then(|field| field.relationship());
            if let Some(options) = relationship {
                let Some((_, related)) = self.related(panel).into_iter().find(|(name, _)| *name == field) else {
                    return Err(laravel::abort(404));
                };
                if !related.authorization().can_view_any(Some(user)).await? {
                    return Err(laravel::abort(403));
                }
                let mut options: RecordOptions = options.clone();
                options.set_search(search);
                return related.reads().record_options(user, &options).await;
            }
            match self.filters.dependent_options(field, parent).await? {
                Some(options) => Ok(options),
                None => Err(laravel::abort(404)),
            }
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

    fn navigation(&self) -> Option<Navigation> {
        // The home dashboard is the panel's own Dashboard item.
        let shown = D::SHOULD_REGISTER_NAVIGATION && !Self::is_home();
        shown.then_some(Navigation {
            label: D::NAVIGATION_LABEL.or(D::TITLE).unwrap_or_default().into(),
            icon: D::NAVIGATION_ICON,
            group: D::NAVIGATION_GROUP,
            sort: D::NAVIGATION_SORT,
            parent: D::NAVIGATION_PARENT_ITEM,
            active_icon: D::NAVIGATION_ACTIVE_ICON,
        })
    }

    fn navigation_badge<'a>(&'a self, _user: &'a D::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        None
    }

    fn can_access<'a>(&'a self, user: &'a D::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(D::authorize(user).await?.allowed()) })
    }

    fn authorize<'a>(&'a self, user: &'a D::User) -> BoxFuture<'a, Access> {
        Box::pin(D::authorize(user))
    }

    fn header_actions(&self) -> &dyn Any {
        &self.actions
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
            self.actions.upload_rules(user, action, path).await
        })
    }

    fn related_models(&self) -> Vec<(&'static str, TypeId)> {
        self.filters
            .fields()
            .filter_map(|field| Some((field.name(), field.relationship()?.model()?)))
            .collect()
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        D::CLUSTER
    }

    fn routes(&self, route: &mut Router) {
        (self.routes)(self, route);
    }
}

impl<D: Dashboard> RegisteredDashboard<D> {
    /// Adds the dashboard's routes, to the handlers of the panel `I`.
    fn add_routes<I: PanelId>(&self, route: &mut Router) {
        let path = page_path(&self.path);
        // The panel routes its own path to the home dashboard, which `Redirect::intended` names.
        if !Self::is_home() {
            route.get(&path, handlers::page::<D, I>);
        }
        route.get(&format!("{path}/fields/{{field}}/options"), handlers::options::<D, I>);
        route
            .post(&format!("{path}/actions/{{action}}"), page_action_runs::store::<D, I>)
            .middleware(HandlePrecognitiveRequests);
    }
}

/// The path of the dashboard at `path` under the panel: the panel's own for the home dashboard.
fn page_path(path: &str) -> String {
    match path {
        "" => String::new(),
        path => format!("/{path}"),
    }
}

/// The panel's registered dashboard `D`.
pub(crate) fn find<D: Dashboard>(panel: &AnyPanel<D::User>) -> laravel::Result<&RegisteredDashboard<D>> {
    panel
        .pages
        .iter()
        .find(|page| page.page_type() == TypeId::of::<D>())
        .and_then(|page| page.as_any().downcast_ref())
        .ok_or_else(|| laravel::abort(404))
}
