use halogen::Dashboard;
use halogen::form::{DatePicker, Form};
use halogen::widgets::Widgets;
use laravel::time::civil;
use serde::{Deserialize, Serialize};

use crate::admin::widgets::{
    AudienceOverview, NewSubscribers, NextMeetup, PendingComments, PostsByCategory, WriterFees,
};
use crate::models::{CommentPolicy, PostPolicy, SubscriberPolicy, User};

/// What the dashboard's widgets read, from the query string, as `filters[from]=2026-11-01`.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct DashboardFilters {
    /// The first day the charts count from: 30 days ago, unless set.
    pub from: Option<civil::Date>,
}

/// The panel's home page: the editor-in-chief's morning.
pub struct AdminDashboard;

impl Dashboard for AdminDashboard {
    type User = User;
    type Filters = DashboardFilters;

    fn filters(form: Form<DashboardFilters>) -> Form<DashboardFilters> {
        form.components((DatePicker::new(DashboardFilters::from).label("From"),))
    }

    fn widgets(widgets: Widgets<User, DashboardFilters>) -> Widgets<User, DashboardFilters> {
        widgets
            .add_with::<AudienceOverview>(|widget| widget.can_view(SubscriberPolicy::view_any).column_span_full())
            .add_with::<WriterFees>(|widget| widget.can_view(PostPolicy::view_fee))
            .add_with::<NewSubscribers>(|widget| widget.can_view(SubscriberPolicy::view_any))
            .add::<PostsByCategory>()
            .add_with::<PendingComments>(|widget| widget.can_view(CommentPolicy::view_any))
            .add::<NextMeetup>()
    }
}
