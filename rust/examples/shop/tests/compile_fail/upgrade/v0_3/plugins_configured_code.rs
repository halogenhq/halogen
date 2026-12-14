use app::*;
//#region upgrade/0-3/20
use halogen::{Panel, Plugin};

use crate::models::User;

#[derive(Default)]
pub struct StockAlerts;
#[derive(Default)]
pub struct StockAlertsConfig {
    pub threshold: i32,
}
impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    const SCHEMA: u32 = 1;
    type Config = StockAlertsConfig;

    fn register(&self, panel: Panel<User>, _config: &StockAlertsConfig) -> Panel<User> {
        panel
    }

    async fn boot(&self, _panel: &Panel<User>, config: &StockAlertsConfig) -> laravel::Result<()> {
        match config.threshold > 0 {
            true => Ok(()),
            false => Err(laravel::Error::msg("STOCK_ALERTS_THRESHOLD must be above 0")),
        }
    }
}
//#endregion upgrade/0-3/20
fn main() {}
