//! The panel's dashboard: its widgets, and the typed filters that they read.

use std::sync::Arc;

use laravel::inertia::Props;

use crate::Panel;
use crate::action::Input;
use crate::action::form_action::form_actions_problem;
use crate::form::Form;
use crate::form::state::live_fields_problem;
use crate::http::PanelUser;
use crate::resource::BoxFuture;
use crate::schema::{self, Breakpoints, Version};
use crate::widgets::{Location, WidgetConfiguration, Widgets, filters, props};

/// The panel's dashboard, its home page: widgets in a grid, which read the dashboard's filters.
///
/// ```ignore
/// #[derive(halogen::Input, Serialize, Deserialize)]
/// pub struct DashboardFilters {
///     pub from: Option<civil::Date>,
/// }
///
/// pub struct AdminDashboard;
///
/// impl Dashboard for AdminDashboard {
///     type User = User;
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
/// the defaults.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a dashboard",
    label = "no `impl halogen::Dashboard` for this type",
    note = "implement `Dashboard` with the widgets it lists in `fn widgets`"
)]
pub trait Dashboard: Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// The filters that the widgets read: a struct that derives `halogen::Input`, or `()` for a
    /// dashboard without filters.
    type Filters: Input + Sync;

    /// The dashboard's heading and the title of its browser tab: the panel's own "Dashboard",
    /// translated, unless set.
    const TITLE: Option<&'static str> = None;

    /// The columns that the widgets lay out in: two from the `md` breakpoint up, unless set.
    fn columns() -> Breakpoints<u8> {
        Breakpoints {
            md: Some(2),
            ..Breakpoints::default()
        }
    }

    /// The form of the filters, built on `form`. None by default.
    fn filters(form: Form<Self::Filters>) -> Form<Self::Filters> {
        form
    }

    /// The widgets, in the order they show.
    fn widgets(widgets: Widgets<Self::User, Self::Filters>) -> Widgets<Self::User, Self::Filters>;
}

/// The dashboard that [`Panel::dashboard`](crate::Panel::dashboard) registered, with its type erased.
pub(crate) trait AnyDashboard<U>: Send + Sync + 'static {
    /// The dashboard's schema for `user`, with its filters' form when it has one.
    fn schema(&self) -> schema::Dashboard;

    /// The props of the dashboard for `user` at `query_string`: its schema, its filters' values and
    /// errors, and its widgets' data.
    fn props<'a>(&'a self, panel: &'a Panel<U>, user: &'a U, query_string: &'a str) -> BoxFuture<'a, Props>;
}

pub(crate) struct RegisteredDashboard<D: Dashboard> {
    filters: Form<D::Filters>,
    widgets: Vec<WidgetConfiguration<D::User, D::Filters>>,
}

impl<D: Dashboard> RegisteredDashboard<D> {
    /// Builds the dashboard's filters form and its widgets.
    pub(crate) fn new() -> Self {
        Self {
            filters: D::filters(Form::new()),
            widgets: D::widgets(Widgets::new()).into_vec(),
        }
    }

    /// The dashboard's widgets, in order.
    pub(crate) fn widgets(&self) -> &[WidgetConfiguration<D::User, D::Filters>] {
        &self.widgets
    }

    /// What keeps the dashboard from booting, each naming the dashboard `name`: its filters' fields
    /// read one another in a cycle, or a field needs what only a resource has: a `unique` rule, which
    /// needs a table, options that a resource's routes serve, as a relationship select or a select
    /// whose options follow another field, or an `after_state_updated`, which only a resource's form
    /// runs.
    pub(crate) fn problems(&self, name: &str) -> Vec<String> {
        let mut problems = Vec::new();
        if let Err(error) = self.filters.check(&[]) {
            problems.push(format!("{name}'s filters: {error}"));
        }
        for field in self.filters.fields() {
            let need = if field.is_unique() {
                "a `unique` rule needs a table"
            } else if field.relationship().is_some() || field.options_from().is_some() {
                "its options need a resource to serve them"
            } else {
                continue;
            };
            problems.push(format!("{name}'s filters can't have `{}`: {need}", field.name()));
        }
        problems.extend(live_fields_problem(&self.filters, &format!("{name}'s filters")));
        problems.extend(form_actions_problem(&self.filters, &format!("{name}'s filters")));
        problems
    }
}

impl<D: Dashboard> AnyDashboard<D::User> for RegisteredDashboard<D> {
    fn schema(&self) -> schema::Dashboard {
        let form = self.filters.to_schema();
        schema::Dashboard {
            v: Version,
            title: D::TITLE.unwrap_or_default().into(),
            columns: D::columns(),
            filters: (!form.components.is_empty()).then_some(form),
            widgets: Vec::new(),
        }
    }

    fn props<'a>(
        &'a self,
        panel: &'a Panel<D::User>,
        user: &'a D::User,
        query_string: &'a str,
    ) -> BoxFuture<'a, Props> {
        Box::pin(async move {
            let filters = filters::validate(&self.filters, user, query_string).await?;
            let (widgets, mut props) = props(
                panel,
                user,
                &self.widgets,
                Arc::new(filters.filters),
                Location::Dashboard,
                query_string,
            )
            .await?;
            let mut schema = self.schema();
            if schema.title.is_empty() {
                schema.title = panel.trans("pages.dashboard.title", &[]);
            }
            if schema.filters.is_some() {
                schema.filters = Some(self.filters.schema_for(user).await?.0);
            }
            schema.widgets = widgets;
            props.insert("dashboard", schema);
            props.insert("filters", filters.values);
            props.insert("filterErrors", filters.errors);
            Ok(props)
        })
    }
}
