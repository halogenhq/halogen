//! The Stock alerts plugin conforms to the panel's plugin contract, which the panel's boot checks, and
//! its list of the products that run low downloads for the admins alone.

use app::admin::plugins::StockAlerts;
use app::models::{Product, User};
use halogen::testing::assert_plugin_conforms;
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;

#[test]
fn stock_alerts_conforms() {
    assert_plugin_conforms::<User, StockAlerts, React>();
}

#[laravel::test]
async fn admins_download_the_products_that_run_low(app: Application) -> laravel::Result<()> {
    let low = create!(Product::factory() { stock: 3 }).await?;
    create!(Product::factory() { stock: 40 }).await?;

    app.get("/admin/stock-alerts/low-stock")
        .await
        .assert_redirect_to("/admin/login");
    let staff = User::factory().staff().create().await?;
    app.get("/admin/stock-alerts/low-stock")
        .acting_as(&staff)
        .await
        .assert_forbidden();
    let admin = User::factory().create().await?;
    let download = app.get("/admin/stock-alerts/low-stock").acting_as(&admin).await;
    download.assert_ok();
    assert_eq!(download.header("content-type"), Some("text/csv; charset=utf-8"));
    assert_eq!(download.text(), format!("sku,name,stock\n{},{},3\n", low.sku, low.name));
    Ok(())
}
