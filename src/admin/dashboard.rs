use halogen::Dashboard;
use halogen::form::{DatePicker, Form, Grid, Select, Toggle};
use halogen::widgets::Widgets;
use laravel::time::{ToSpan, civil};
use serde::{Deserialize, Serialize};

use crate::admin::resources::STATUSES;
use crate::admin::widgets::{Activity, LatestPosts, PostCosts, PostsOverview};
use crate::models::{PostPolicy, User};

/// What the dashboard's widgets read, from the query string, as `filters[status]=draft`.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct DashboardFilters {
    /// The status of the posts that the overview counts and the latest posts list: any, unless set.
    pub status: Option<String>,
    /// The first day of the activity chart: 30 days ago, unless set.
    pub from: Option<civil::Date>,
    /// Whether the latest posts list only those that are published, which the query string carries
    /// as `filters[published_only]=true`.
    #[serde(default)]
    pub published_only: bool,
}

/// The panel's home page: an overview of the posts that the user may list, their activity, and the
/// latest of them; and for admins, what they cost.
pub struct AdminDashboard;

impl Dashboard for AdminDashboard {
    type User = User;
    type Filters = DashboardFilters;

    fn filters(form: Form<DashboardFilters>) -> Form<DashboardFilters> {
        form.components((Grid::new().columns(2).schema((
            Select::new(DashboardFilters::status).options(STATUSES),
            DatePicker::new(DashboardFilters::from).label("Activity from"),
            Toggle::new(DashboardFilters::published_only).label("Published posts only"),
        )),))
    }

    fn widgets(widgets: Widgets<User, DashboardFilters>) -> Widgets<User, DashboardFilters> {
        widgets
            .add_with::<PostsOverview>(|widget| widget.cache(1.minute(), 5.minutes()))
            .add::<Activity>()
            .add_with::<PostCosts>(|widget| widget.can_view(PostPolicy::view_cost))
            .add::<LatestPosts>()
    }
}
