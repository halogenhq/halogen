//! The test samples of docs/tables/tabs-and-saved-views.md.

mod test_tab {
    //#region tables/saved-views/tabs-5
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_pending_tab_holds_pending_orders(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let pending = create!(Order::factory() { status: OrderStatus::Pending }).await?;
        let shipped = create!(Order::factory() { status: OrderStatus::Shipped }).await?;

        for (order, count) in [(&pending, 1), (&shipped, 0)] {
            app.halogen()
                .query([("tab", "pending")])
                .search(&order.number)
                .index::<OrderResource>()
                .acting_as(&staff)
                .await
                .assert_halogen()
                .assert_count_table_records(count);
        }
        Ok(())
    }
    //#endregion tables/saved-views/tabs-5
}
