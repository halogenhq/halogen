//! The test samples of docs/rust/tables/text-column.md.

mod testing {
    //#region tables/text-column/34
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_list_exposes_its_declared_values(
        app: Application,
    ) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        app.halogen()
            .index::<OrderResource>()
            .acting_as(&user)
            .await
            .assert_halogen()
            .resource::<OrderResource>()
            .assert_table_column_exists(Order::total);
        Ok(())
    }
    //#endregion tables/text-column/34
}
