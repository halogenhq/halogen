//! The test samples of docs/rust/tables/relationship-columns.md.

mod testing {
    //#region tables/relationship-columns/9
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_list_exposes_its_declared_values(
        app: Application,
    ) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        let order = Order::factory().create().await?;

        app.halogen()
            .search(&order.number)
            .index::<OrderResource>()
            .acting_as(&user)
            .await
            .assert_halogen()
            .equals("records.data.0.items_count", 0);
        Ok(())
    }
    //#endregion tables/relationship-columns/9
}
