//! Samples for docs/test-and-deploy/performance.md.

mod show_list_records_2 {
    //#region test-and-deploy/performance/large-tables-8
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_customers_arrive_after_the_list(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let customer = Customer::factory().create().await?;

        app.halogen()
            .search(&customer.name)
            .index::<CustomerResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .load_table()
            .await
            .assert_can_see_table_records([customer.id]);
        Ok(())
    }
    //#endregion test-and-deploy/performance/large-tables-8
}
