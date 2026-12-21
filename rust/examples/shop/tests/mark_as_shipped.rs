//! The team ships the open orders from the list, one at a time or a selection at
//! once, and an order that has left the warehouse never ships twice.

//#region getting-started/tutorial-ship/tests-3
use app::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_ship_a_pending_order(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let panel = app.halogen();

    panel
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .from(&panel.index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(
            Status::Success,
            &format!("Order #{} shipped.", order.number),
        );

    let order = Order::find_or_fail(order.id).await?;
    assert_eq!(order.status, OrderStatus::Shipped);
    assert!(order.shipped_at.is_some());
    Ok(())
}

#[laravel::test]
async fn a_delivered_order_never_ships_again(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { status: OrderStatus::Delivered }).await?;

    app.halogen()
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_selection_ships_its_open_orders(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = Order::factory().create().await?;
    let delivered = create!(Order::factory() { status: OrderStatus::Delivered }).await?;
    let panel = app.halogen();

    panel
        .call_bulk_action::<OrderResource, MarkSelectedAsShipped>(
            [&pending.number, &delivered.number],
            (),
        )
        .acting_as(&staff)
        .from(&panel.index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Mark as shipped: done for 1, skipped 1.");

    assert_eq!(
        Order::find_or_fail(pending.id).await?.status,
        OrderStatus::Shipped
    );
    Ok(())
}
//#endregion getting-started/tutorial-ship/tests-3
