//! The test samples of docs/rust/tables/select-column.md.

mod testing {
    //#region tables/select-column/10
    use app::docs::tables::select_column::usage::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use app::policies::AdminPolicy;
    use halogen::testing::prelude::*;
    use halogen::{Panel, Status};
    use halogen_react::React;
    use laravel::testing::prelude::*;

    /// The shop's panel with the page's orders, whose status is a select.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_status_column() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<OrderResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_status_column)]
    async fn the_staff_move_an_order_to_processing(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;

        app.halogen()
            .update_column::<OrderResource, _>(
                &order.number,
                Order::status,
                OrderStatus::Processing,
            )
            .acting_as(&staff)
            .from("/admin/orders")
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, "Order saved");
        assert_eq!(
            Order::find_or_fail(order.id).await?.status,
            OrderStatus::Processing
        );

        app.halogen()
            .update_column::<OrderResource, _>(&order.number, Order::status, "lost")
            .acting_as(&staff)
            .from("/admin/orders")
            .await
            .assert_invalid(&["status"]);
        Ok(())
    }
    //#endregion tables/select-column/10
}
