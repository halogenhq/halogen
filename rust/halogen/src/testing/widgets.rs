use serde::de::DeserializeOwned;

use crate::dashboard::RegisteredDashboard;
use crate::schema;
use crate::widgets::CustomWidget;
use crate::widgets::{ChartWidget, StatsOverviewWidget, WidgetContent};
use crate::{Admin, Dashboard};

/// The schema of the dashboard `D` as its page carries it before a request fills it in: its title,
/// its columns, the form of its filters with every field, whether it keeps them and where they show,
/// and its header actions, with no URL and no widgets, which the panel's path and the user decide.
/// Builder parity reads it, and a case of the schema corpus adds the widgets that the page shows.
pub fn dashboard_schema<D: Dashboard>() -> schema::Dashboard {
    RegisteredDashboard::<D>::new::<Admin>().schema()
}

/// What a page receives of a widget's content, which
/// [`widget_data`](super::AssertableHalogenPage::widget_data) reads typed.
#[diagnostic::on_unimplemented(
    message = "a test can't read `{Self}`'s data typed",
    label = "no typed data for this widget content",
    note = "a table widget's records are a resource's table: assert on them through the resource's list"
)]
pub trait WidgetData: WidgetContent {
    /// The data, as the page receives it.
    type Data: DeserializeOwned;
}

impl WidgetData for StatsOverviewWidget {
    type Data = schema::StatsOverview;
}

impl WidgetData for ChartWidget {
    type Data = schema::Chart;
}

impl<P: CustomWidget + DeserializeOwned> WidgetData for P {
    type Data = P;
}
