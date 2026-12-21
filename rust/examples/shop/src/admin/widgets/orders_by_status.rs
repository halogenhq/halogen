//#region getting-started/tutorial-actions/dashboard-5
//#region widgets/charts/3
use halogen::widgets::{ChartWidget, Context, Partition, Widget};
use laravel::time::ToSpan;

use crate::models::{Order, User};

/// How the orders of the last 30 days stand, one slice per status.
#[derive(Widget)]
pub struct OrdersByStatus;

impl Widget for OrdersByStatus {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Orders by status");
    const DESCRIPTION: Option<&'static str> = Some("Placed in the last 30 days.");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let since = laravel::now() - 30.days();
        let orders = context
            .scope::<Order>(Order::query())
            .filter(Order::placed_at.ge(&since));
        let statuses = Partition::of(orders, Order::status).count().await?;
        Ok(ChartWidget::doughnut().partition("Orders", &statuses))
    }
}
//#endregion getting-started/tutorial-actions/dashboard-5
//#endregion widgets/charts/3
