//! The test samples of docs/rust/tables/column-basics.md.

mod testing {
    //#region tables/column-basics/20
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_list_exposes_its_declared_values(
        app: Application,
    ) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        app.halogen()
            .index::<CustomerResource>()
            .acting_as(&user)
            .await
            .assert_halogen()
            .resource::<CustomerResource>()
            .assert_table_column_exists(Customer::country);
        Ok(())
    }
    //#endregion tables/column-basics/20
}
