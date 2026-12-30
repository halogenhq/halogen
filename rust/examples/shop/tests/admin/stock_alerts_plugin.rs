//! The Stock alerts plugin conforms to the panel's plugin contract, which the panel's
//! boot checks, its notice's props are what their schema describes, and its list of the
//! products that run low downloads for the admins alone.

//#region extending/build-a-plugin/7
use app::admin::plugins::StockAlerts;
use app::models::{Product, User};
use halogen::testing::assert_plugin_conforms;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;

#[test]
fn stock_alerts_conforms() {
    assert_plugin_conforms::<User, React>(StockAlerts::default());
}

/// The active products with fewer than 10 units, fewest first: one with 3 and the seed's
/// studio headphones, which only an admin may download.
#[laravel::test]
async fn admins_download_the_products_that_run_low(
    app: Application,
) -> laravel::Result<()> {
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
    let download = app
        .get("/admin/stock-alerts/low-stock")
        .acting_as(&admin)
        .await;
    download.assert_ok();
    assert_eq!(
        download.header("content-type"),
        Some("text/csv; charset=utf-8")
    );
    assert_eq!(
        download.text(),
        format!(
            "sku,name,stock\n{},{},3\nAUD-1003,Studio Monitor Headphones,8\n",
            low.sku, low.name
        )
    );
    Ok(())
}

/// The seed's studio headphones are the one product that runs low.
#[laravel::test]
async fn the_notice_counts_the_products_that_run_low(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let props = app
        .get("/admin")
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_render_hook_props(
            "StockAlertsNotice",
            include_str!("../../resources/js/halogen/stock-alerts-notice.schema.json"),
        )
        .await;
    assert_eq!(props["count"], 1);
    assert_eq!(props["threshold"], 10);
    assert_eq!(
        props["url"],
        "http://localhost/admin/stock-alerts/low-stock"
    );
    Ok(())
}
//#endregion extending/build-a-plugin/7
