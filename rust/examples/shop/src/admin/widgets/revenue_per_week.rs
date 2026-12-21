//#region getting-started/tutorial-actions/dashboard-3
//#region widgets/charts/1
use halogen::schema::NumberFormat;
use halogen::widgets::{ChartWidget, Context, Curve, Interval, Trend, Widget};

use crate::models::{Order, OrderStatus, User};

/// The revenue of each of the last 16 weeks.
#[derive(Widget)]
pub struct RevenuePerWeek;

impl Widget for RevenuePerWeek {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Revenue per week");
    const DESCRIPTION: Option<&'static str> =
        Some("The last 16 weeks, cancelled orders excluded.");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let paid = context
            .scope::<Order>(Order::query())
            .filter(Order::status.ne(OrderStatus::Cancelled));
        let weeks = Trend::of(paid, Order::placed_at)
            .per(Interval::Week)
            .last(16)
            .sum(Order::total)
            .await?;
        Ok(ChartWidget::area()
            .trend("Revenue", &weeks)
            .curve(Curve::Smooth)
            .y_axis(NumberFormat {
                currency: Some("USD".into()),
                decimal_places: Some(0),
                ..NumberFormat::default()
            }))
    }
}
//#endregion getting-started/tutorial-actions/dashboard-3
//#endregion widgets/charts/1
