use app::*;
//#region upgrade/0-3/5
use halogen::widgets::{Context, StatsOverviewWidget, Widget};

use crate::models::User;

pub struct ShopOverview;

impl Widget for ShopOverview {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;
    async fn content(_: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        Ok(StatsOverviewWidget::new([]))
    }
}
//#endregion upgrade/0-3/5
fn main() {}
