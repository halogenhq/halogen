//! The samples of docs/panels/pages.md.

use std::collections::HashMap;

use app::models::{Order, OrderStatus, User};
use halogen::AssetModule;
use halogen::custom::CustomPage;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use panels::pages::declare_page_handlers::ScanToShipPage;
use panels::pages::read_the_address::SalesYearPage;
use panels::pages::read_the_request::PackingPage;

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

fn with_the_sales_page() -> Application {
    let module = AssetModule::embedded(
        React,
        "sales",
        laravel::embed!("tests/fixtures/pages"),
        "scan-to-ship.js",
    )
    .pages([SalesYearPage::COMPONENT]);
    app::testing::create_with(
        app::admin::panel()
            .custom_page::<SalesYearPage>()
            .asset_module(module),
    )
}

#[laravel::test(app = with_the_sales_page)]
async fn a_page_counts_the_orders_of_the_year_in_its_address(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    create!(Order::factory() {
        placed_at: laravel::now()
    })
    .await?;

    let year = laravel::now().year();
    app.get(format!("/admin/sales/{year}"))
        .acting_as(&staff)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("props.year", year)
        .equals("props.orders", 1);
    for missing in ["1999", "last"] {
        app.get(format!("/admin/sales/{missing}"))
            .acting_as(&staff)
            .await
            .assert_not_found();
    }
    Ok(())
}

fn with_the_packing_page() -> Application {
    let module = AssetModule::embedded(
        React,
        "packing",
        laravel::embed!("tests/fixtures/pages"),
        "scan-to-ship.js",
    )
    .pages([PackingPage::COMPONENT]);
    app::testing::create_with(
        app::admin::panel()
            .custom_page::<PackingPage>()
            .asset_module(module),
    )
}

#[laravel::test(app = with_the_packing_page)]
async fn a_page_reads_the_address_and_the_session(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;

    app.get("/admin/packing?hours=100")
        .acting_as(&staff)
        .with_session(HashMap::from([("packing_country", "Canada")]))
        .await
        .assert_halogen()
        .equals("props.hours", 72)
        .equals("props.country", "Canada");
    Ok(())
}

fn with_the_packing_board() -> Application {
    app::testing::configure(app::configure_with(app::admin::panel()))
        .with_routing(|routing, _| {
            routing.web(panels::pages::own_html::routes);
        })
        .create()
}

#[laravel::test(app = with_the_packing_board)]
async fn a_login_to_the_panel_opens_a_page_of_html_beside_it(
    app: Application,
) -> laravel::Result<()> {
    create!(User::factory() { email: "ana@example.com" }).await?;

    app.get("/packing-board").await.assert_unauthorized();
    let login = app
        .post("/admin/login")
        .json(json!({ "email": "ana@example.com", "password": "password" }))
        .await;
    app.get("/packing-board")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_see("Packing board")
        .assert_header_missing("content-security-policy");
    Ok(())
}
