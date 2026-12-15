use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};

use crate::models::User;

/// Figures side by side, which `Stat::of(Post::query()).count()` and
/// `Stat::of(Order::query()).sum(Order::total)` compute from a model's records.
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
