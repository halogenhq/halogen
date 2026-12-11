use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};

use crate::models::User;

/// Figures side by side, which `Stat::count::<Post>()` and `Stat::sum(Order::total)` compute from a
/// model's records.
#[derive(Widget)]
pub struct SalesOverview;

impl Widget for SalesOverview {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        Ok(StatsOverviewWidget::new([Stat::new("Sales Overview", 0)]))
    }
}
