//! Samples for docs/test-and-deploy/index.md.

mod first_request {
    //#region test-and-deploy/index/2
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn staff_see_the_pending_orders(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let pending = create!(Order::factory() { number: "87001" }).await?;
        let shipped =
            create!(Order::factory() { number: "87002", status: OrderStatus::Shipped })
                .await?;

        app.halogen()
            .query([("tab", "pending")])
            .search("8700")
            .index::<OrderResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .resource::<OrderResource>()
            .assert_table_column_exists(Order::number)
            .assert_count_table_records(1)
            .assert_can_see_table_records([&pending.number])
            .assert_can_not_see_table_records([&shipped.number]);
        Ok(())
    }
    //#endregion test-and-deploy/index/2
}
