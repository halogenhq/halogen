//! The test samples of docs/rust/tables/date-filter.md.

mod testing {
    //#region tables/date-filter/6
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;
    use laravel::time::Timestamp;

    #[laravel::test]
    async fn the_list_keeps_the_orders_of_a_span(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let placed_at: Timestamp = "2026-11-20T15:00:00Z".parse()?;
        let order = create!(Order::factory() { placed_at: placed_at }).await?;

        for (span, count) in [("2026-11-01..2026-11-30", 1), ("2026-12-01..", 0)] {
            app.halogen()
                .filter(Order::placed_at, span)
                .search(&order.number)
                .index::<OrderResource>()
                .acting_as(&admin)
                .await
                .assert_halogen()
                .assert_count_table_records(count);
        }
        Ok(())
    }
    //#endregion tables/date-filter/6
}
