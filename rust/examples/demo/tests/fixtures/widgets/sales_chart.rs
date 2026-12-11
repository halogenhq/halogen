use halogen::widgets::{ChartWidget, Context, Dataset, Widget};

use crate::models::User;

/// A chart of datasets with a value per label, such as a `Trend` of a model's records per day.
#[derive(Widget)]
pub struct SalesChart;

impl Widget for SalesChart {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Sales Chart");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        Ok(ChartWidget::line()
            .labels(["Mon", "Tue", "Wed"])
            .dataset(Dataset::new("Sales Chart", [1.0, 3.0, 2.0])))
    }
}
