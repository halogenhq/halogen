//! Samples for docs/testing/actions-and-accounts.md.

mod accounts;
mod events_and_notifications;
mod product_actions;
mod tenancy;

mod run_record_action {
    //#region test-and-deploy/test-actions/1
    use app::admin::actions::MarkAsShipped;
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::Status;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn staff_ship_a_pending_order_once(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = create!(Order::factory() { number: "87101" }).await?;
        let panel = app.halogen();

        panel
            .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
            .acting_as(&staff)
            .from(&panel.index_url::<OrderResource>())
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, "Order #87101 shipped.");
        let shipped = Order::find_or_fail(order.id).await?;
        assert_eq!(shipped.status, OrderStatus::Shipped);
        assert!(shipped.shipped_at.is_some());

        panel
            .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
            .acting_as(&staff)
            .await
            .assert_forbidden();
        Ok(())
    }
    //#endregion test-and-deploy/test-actions/1
}

mod check_page_offers {
    //#region test-and-deploy/test-actions/2
    use app::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::action::DeleteAction;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn only_an_open_order_offers_to_ship(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let pending = create!(Order::factory() { number: "87001" }).await?;
        let delivered =
            create!(Order::factory() { number: "87002", status: OrderStatus::Delivered })
                .await?;

        app.halogen()
            .search("8700")
            .index::<OrderResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .assert_record_action_visible::<MarkAsShipped>(&pending.number)
            .assert_record_action_hidden::<MarkAsShipped>(&delivered.number)
            .assert_record_action_hidden::<DeleteAction>(&pending.number)
            .assert_bulk_action_visible::<MarkSelectedAsShipped>()
            .assert_action_has_label::<MarkSelectedAsShipped>("Mark as shipped");
        Ok(())
    }
    //#endregion test-and-deploy/test-actions/2
}

mod run_bulk_action {
    //#region test-and-deploy/test-actions/3
    use app::admin::actions::MarkSelectedAsShipped;
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::prelude::*;
    use halogen::{Notification, Status};
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_selection_ships_its_open_orders(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let pending = Order::factory().create().await?;
        let delivered =
            create!(Order::factory() { status: OrderStatus::Delivered }).await?;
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
            .assert_notification(
                Notification::new("Mark as shipped: done for 1, skipped 1.")
                    .body(format!(
                        "{} skipped: Only a pending or processing order ships.",
                        delivered.number
                    ))
                    .status(Status::Warning),
            );
        assert_eq!(
            Order::find_or_fail(pending.id).await?.status,
            OrderStatus::Shipped
        );
        assert_eq!(
            Order::find_or_fail(delivered.id).await?.status,
            OrderStatus::Delivered
        );
        Ok(())
    }
    //#endregion test-and-deploy/test-actions/3
}
