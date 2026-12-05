use serde::de::DeserializeOwned;

use crate::schema;
#[cfg(feature = "custom-components")]
use crate::widgets::CustomWidget;
use crate::widgets::{ChartWidget, StatsOverviewWidget, WidgetContent};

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

#[cfg(feature = "custom-components")]
impl<P: CustomWidget + DeserializeOwned> WidgetData for P {
    type Data = P;
}
