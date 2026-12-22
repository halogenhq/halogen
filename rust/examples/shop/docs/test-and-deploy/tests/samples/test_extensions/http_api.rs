//! Samples for docs/testing/plugins-and-apis.md.

//#region test-and-deploy/test-extensions/http-api-1
use app::models::{Order, User};
use halogen::ai::Scope;
use halogen::testing::prelude::*;
use integrations::http_api::{enable_api, orders::OrderResource};
use laravel::model::create;
use laravel::testing::prelude::*;

/// Omit `app = with_api` if the application's own panel serves the API.
fn with_api() -> Application {
    app::testing::create_with(enable_api::panel())
}

#[laravel::test(app = with_api)]
async fn a_script_corrects_the_notes_of_the_order_it_read(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "87263" }).await?;
    let api = app
        .halogen()
        .api(&staff)
        .scopes([Scope::Read, Scope::Write]);

    let read = api.get::<OrderResource>(&order.number).await;
    read.assert_ok();
    let etag = read.header("etag").expect("the order's version");

    api.patch::<OrderResource>(&order.number, json!({ "notes": "Leave at the door" }))
        .header("if-match", etag)
        .await
        .assert_ok();
    assert_eq!(
        Order::find_or_fail(order.id).await?.notes.as_deref(),
        Some("Leave at the door")
    );
    Ok(())
}
//#endregion test-and-deploy/test-extensions/http-api-1

#[laravel::test(app = with_api)]
async fn only_a_valid_write_with_the_current_tag_changes_the_order(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "87263" }).await?;
    let api = app
        .halogen()
        .api(&staff)
        .scopes([Scope::Read, Scope::Write]);
    let read = api.get::<OrderResource>(&order.number).await;
    read.assert_ok();
    let etag = read.header("etag").expect("the order's version");

    //#region test-and-deploy/test-extensions/http-api-2
    let key = &order.number;
    let change = json!({ "notes": "Leave at the door" });
    api.patch::<OrderResource>(key, change.clone())
        .await
        .assert_precondition_required();

    api.patch::<OrderResource>(key, json!({ "shipping_country": "" }))
        .header("if-match", etag)
        .await
        .assert_problem(422, "/shipping_country");

    api.patch::<OrderResource>(key, change)
        .header("if-match", etag)
        .await
        .assert_ok();
    let stale = api
        .patch::<OrderResource>(key, json!({ "notes": "Call first" }))
        .header("if-match", etag)
        .await;
    stale.assert_precondition_failed();
    assert_eq!(stale.json()["record"]["notes"], "Leave at the door");

    let stored = Order::find_or_fail(order.id).await?;
    assert_eq!(stored.notes.as_deref(), Some("Leave at the door"));
    assert_eq!(stored.shipping_country, order.shipping_country);
    //#endregion test-and-deploy/test-extensions/http-api-2
    Ok(())
}

//#region test-and-deploy/test-extensions/http-api-3
use app::admin::actions::MarkSelectedAsShipped;
use app::models::OrderStatus;

#[laravel::test(app = with_api)]
async fn the_warehouse_ships_all_matching_orders_but_one(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let held = create!(Order::factory() {
        number: "87270", status: OrderStatus::Processing
    })
    .await?;
    let ready = create!(Order::factory() {
        number: "87271", status: OrderStatus::Processing
    })
    .await?;
    let api = app
        .halogen()
        .api(&staff)
        .scopes([Scope::Read, Scope::Actions]);
    let body = json!({
        "selection": {
            "all": true, "read": "processing", "search": "8727", "except": ["87270"]
        }
    });

    app.halogen()
        .api(&staff)
        .action::<MarkSelectedAsShipped>(body.clone())
        .await
        .assert_problem_status(403);

    let response = api.action::<MarkSelectedAsShipped>(body).await;
    response.assert_ok();
    let records = &response.json()["records"];
    assert_eq!(records.as_array().unwrap().len(), 1);
    assert_eq!(records[0]["key"], ready.number);
    assert_eq!(records[0]["outcome"], "succeeded");
    assert_eq!(
        Order::find_or_fail(ready.id).await?.status,
        OrderStatus::Shipped
    );
    assert_eq!(
        Order::find_or_fail(held.id).await?.status,
        OrderStatus::Processing
    );
    Ok(())
}
//#endregion test-and-deploy/test-extensions/http-api-3
