//! The test samples of docs/rust/tables/query-builder.md.

mod testing {
    //#region tables/query-builder/7
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_segment_keeps_the_orders_not_shipped(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let waiting = Order::factory().create().await?;
        let shipped = create!(Order::factory() {
            status: OrderStatus::Shipped,
            shipped_at: Some(laravel::now().timestamp()),
        })
        .await?;
        let not_shipped = json!({ "0": { "constraint": "shipped_at", "operator": "is_filled.inverse" } });

        for (order, count) in [(&waiting, 1), (&shipped, 0)] {
            app.halogen()
                .filter_named("builder", not_shipped.clone())
                .search(&order.number)
                .index::<OrderResource>()
                .acting_as(&admin)
                .await
                .assert_halogen()
                .assert_count_table_records(count);
        }
        Ok(())
    }
    //#endregion tables/query-builder/7
}
