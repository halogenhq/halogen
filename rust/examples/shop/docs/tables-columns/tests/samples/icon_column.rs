//! The test samples of docs/rust/tables/icon-column.md.

mod testing {
    //#region tables/icon-column/18
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;
    use laravel::time::ToSpan;

    #[laravel::test]
    async fn an_order_left_open_for_days_turns_red(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let placed_at = (laravel::now() - 72.hours()).timestamp();
        let order = create!(Order::factory() { placed_at: placed_at }).await?;

        app.halogen()
            .search(&order.number)
            .index::<OrderResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .equals("records.data.0.$cells.status.color", "danger");
        Ok(())
    }
    //#endregion tables/icon-column/18
}
