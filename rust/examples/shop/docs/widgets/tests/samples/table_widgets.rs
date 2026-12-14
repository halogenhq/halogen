//! The test samples of docs/rust/widgets/table-widgets.md.

mod testing {
    //#region widgets/table-widgets/8
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_paid_orders_wait_to_be_packed(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let paid = create!(Order::factory() { status: OrderStatus::Processing }).await?;
        let pending = Order::factory().create().await?;
        for (order, count) in [(&paid, 1), (&pending, 0)] {
            app.halogen()
                .query([("tab", "processing")])
                .search(&order.number)
                .index::<OrderResource>()
                .acting_as(&staff)
                .await
                .assert_halogen()
                .assert_count_table_records(count);
        }
        Ok(())
    }
    //#endregion widgets/table-widgets/8
}
