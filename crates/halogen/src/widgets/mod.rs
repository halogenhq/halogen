//! Widgets: stats, charts and tables of a resource's records on the dashboard and above or below a
//! resource's pages, each authorized for the user before any of its queries runs, and loaded right
//! after the page, apart from the others.
//!
//! A widget is a type that implements [`Widget`], whose [`Content`](Widget::Content) is what it
//! shows. The dashboard lists its widgets in [`Dashboard::widgets`](crate::Dashboard::widgets), and
//! a resource in its `header_widgets` and `footer_widgets`:
//!
//! ```ignore
//! fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
//!     widgets.add::<PostsOverview>()
//! }
//! ```

mod aggregate;
mod chart;
pub(crate) mod filters;
mod stats;
mod table;
mod widget;

pub use aggregate::{Aggregate, Aggregates, Function, Interval, Number, StatAggregate, Summable, Trend, TrendValue};
pub use chart::{ChartWidget, Dataset};
pub use stats::{Stat, StatsOverviewWidget};
pub use table::TableWidget;
#[cfg(feature = "custom-components")]
pub use widget::CustomWidget;
pub use widget::{Context, Data, Widget, WidgetConfiguration, WidgetContent, WidgetOptions, Widgets};
pub(crate) use widget::{Location, name, prop_name, props, resource_props};

pub use crate::schema::ChartType;
