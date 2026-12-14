//! The test samples of docs/rust/tables/select-column.md.

mod testing {
    use app::docs::tables::select_column::usage::OrderResource;
    use app::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;

    /// The shop's panel with the page's orders, whose status is a select.
    fn with_status_column() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<OrderResource>();
        app::testing::create_with(panel)
    }

    //#region tables/select-column/10
    use app::models::{Order, OrderStatus, User};
    use halogen::Status;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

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
