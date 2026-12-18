//#region tutorial/dashboard/5
//#region widgets/charts/3
use halogen::widgets::{ChartWidget, Context, Dataset, Widget};
use halogen::{HasLabel, HasOptions};
use laravel::time::ToSpan;

use crate::models::{Order, OrderStatus, User};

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
        let mut counts = Vec::new();
        for status in OrderStatus::VALUES {
            let count = context
                .scope::<Order>(Order::query())
                .filter(Order::placed_at.ge(&since))
                .filter(Order::status.eq(*status))
                .count()
                .await?;
            counts.push(count as f64);
        }
        Ok(ChartWidget::doughnut()
            .labels(
                OrderStatus::VALUES
                    .iter()
                    .map(|status| status.label().text()),
            )
            .dataset(Dataset::new("Orders", counts)))
    }
}
//#endregion tutorial/dashboard/5
//#endregion widgets/charts/3
