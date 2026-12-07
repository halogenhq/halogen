use std::time::Duration;

use halogen::Dashboard;
use halogen::form::{DatePicker, Form, Grid};
use halogen::widgets::Widgets;
use laravel::time::{ToSpan, civil, today};
use serde::{Deserialize, Serialize};

use crate::admin::widgets::{
    AudienceOverview, NewSubscribers, NextMeetup, PendingComments, PostsByCategory, WriterFees,
};
use crate::models::{PostPolicy, SubscriberPolicy, User};

/// The days that the dashboard's charts count, from the query string, as `filters[from]=2026-11-01`.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct DashboardFilters {
    /// The first day: 29 days before the last, unless set.
    pub from: Option<civil::Date>,
    /// The last day: today, unless set.
    pub to: Option<civil::Date>,
}

impl DashboardFilters {
    /// The days that the filters name, or else the last 30.
    pub fn days(&self) -> laravel::Result<(civil::Date, civil::Date)> {
        let to = self.to.unwrap_or_else(today);
        let from = match self.from {
            Some(from) => from.min(to),
            None => to.checked_sub(29.days())?,
        };
        Ok((from, to))
    }
}

/// The panel's home page: the editor-in-chief's morning.
pub struct AdminDashboard;

impl Dashboard for AdminDashboard {
    type User = User;
    type Filters = DashboardFilters;

    fn filters(form: Form<DashboardFilters>) -> Form<DashboardFilters> {
        form.components((Grid::new().columns(2).schema((
            DatePicker::new(DashboardFilters::from).label("From"),
            DatePicker::new(DashboardFilters::to)
                .label("To")
                .after_or_equal(DashboardFilters::from),
        )),))
    }

    fn widgets(widgets: Widgets<User, DashboardFilters>) -> Widgets<User, DashboardFilters> {
        widgets
            // The morning's figures show with the page, rather than right after it.
            .add_with::<AudienceOverview>(|widget| widget.eager().column_span_full())
            .add_with::<WriterFees>(|widget| widget.can_view(PostPolicy::view_fee))
            // Counting the subscribers by day is expensive, and changes slowly.
            .add_with::<NewSubscribers>(|widget| {
                widget
                    .can_view(SubscriberPolicy::view_any)
                    .cache(10.minutes(), 1.hour())
            })
            .add::<PostsByCategory>()
            // New comments arrive while the moderators work through the queue, whose table holds its place as it loads.
            .add_with::<PendingComments>(|widget| widget.poll(Duration::from_secs(30)).placeholder_height(320))
            .add::<NextMeetup>()
    }
}
