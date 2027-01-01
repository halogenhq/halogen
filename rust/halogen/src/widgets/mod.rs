//! Widgets: stats, charts and tables of a resource's records on the dashboard and above or below a
//! resource's pages, each authorized for the user before any of its queries runs, and loaded right
//! after the page, apart from the others.
//!
//! A widget is a type that implements [`Widget`], whose [`Content`](Widget::Content) is what it
//! shows. The dashboard lists its widgets in [`Dashboard::widgets`](crate::Dashboard::widgets), the
//! panel adds its own and its plugins' to the home dashboard with
//! [`Panel::widget`](crate::Panel::widget), and a resource lists its widgets in its `header_widgets`
//! and `footer_widgets`:
//!
//! ```ignore
//! fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
//!     widgets.add::<PostsOverview>()
//! }
//! ```

mod aggregate;
mod calendar;
mod chart;
pub(crate) mod filters;
mod planner;
mod stats;
mod table;
mod widget;

pub use aggregate::{
    Aggregate, AggregateQuery, Aggregates, Buckets, Function, GroupRow, Grouped, Groups, Moment, Number, Partition,
    PartitionLabels, PartitionValue, StatAggregate, Stretch, Summable, Trend, TrendRow, TrendValue, Within,
};
pub(crate) use aggregate::{
    Covers, Held, OTHER, TrendTable, Trends, arranged, compared, decimal_average, grouped, last_buckets, other, ranked,
    zero_for_no_sum,
};
pub use calendar::CalendarWidget;
pub use chart::{ChartFilter, ChartWidget, Dataset};
pub use halogen_macros::Widget;
pub use planner::PlannerWidget;
pub use stats::{EmptyState, Formatted, ListUrl, Stat, StatValue, StatsOverviewWidget};
pub use table::{ModelQueryOf, TableWidget};
pub(crate) use table::{TableDefaults, can_list, named_columns, page as table_page, urls_outside_the_list};
pub use widget::CustomWidget;
pub use widget::{
    Context, Data, Widget, WidgetConfiguration, WidgetContent, WidgetName, WidgetOptions, WidgetPage, Widgets,
};
pub(crate) use widget::{
    Location, hidden_by_default_problem, hidden_by_default_problems, placement_problems, prop_name, props,
    resource_props,
};
pub(crate) use widget::{LoneWidget, lone};

pub use crate::schema::props::{CalendarView, PlannerView};
pub use crate::schema::{ChartType, Columns, ContainerSize, Curve, Interval, Responsive, StatRange};
