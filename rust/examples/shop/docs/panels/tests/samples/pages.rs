//! The samples of docs/panels/custom-pages.md.

use std::collections::HashMap;

use app::models::{Order, OrderStatus, User};
use halogen::AssetModule;
use halogen::custom::CustomPage;
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use panels::pages::declare_page_handlers::ScanToShipPage;

fn with_the_station() -> Application {
    let module = AssetModule::embedded(
        React,
        "scan-to-ship",
        laravel::embed!("tests/fixtures/pages"),
        "scan-to-ship.js",
    )
    .pages([ScanToShipPage::COMPONENT]);
    app::testing::create_with(
        app::admin::panel()
            .custom_page::<ScanToShipPage>()
            .asset_module(module),
    )
}

#[laravel::test(app = with_the_station)]
async fn a_packer_ships_a_scanned_order(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() {
        status: OrderStatus::Processing
    })
    .await?;

    app.get("/admin/scan-to-ship")
        .acting_as(&staff)
        .await
        .assert_ok();
    app.post("/admin/scan-to-ship/ship")
        .acting_as(&staff)
        .json(HashMap::from([("number", &order.number)]))
        .await
        .assert_ok()
        .assert_json(HashMap::from([(
            "message",
            format!("Order #{} shipped.", order.number),
        )]));
    let shipped = Order::find_or_fail(order.id).await?;
    assert_eq!(shipped.status, OrderStatus::Shipped);

    app.post("/admin/scan-to-ship/ship")
        .acting_as(&staff)
        .json(HashMap::from([("number", "nope")]))
        .await
        .assert_not_found();
    app.post("/admin/scan-to-ship/refund")
        .acting_as(&staff)
        .json(HashMap::from([("number", &order.number)]))
        .await
        .assert_not_found();
    Ok(())
}
