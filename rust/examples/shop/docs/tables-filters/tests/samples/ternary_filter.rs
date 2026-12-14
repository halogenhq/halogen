//! The test samples of docs/rust/tables/ternary-filter.md.

mod testing {
    //#region tables/ternary-filter/6
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, Order, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_list_finds_the_customers_who_never_ordered(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let buyer = create!(Customer::factory() { name: "Quinn Buyer" }).await?;
        create!(Order::factory() { customer: &buyer }).await?;
        let browser = create!(Customer::factory() { name: "Quinn Browser" }).await?;

        app.halogen()
            .filter_named("has_orders", false)
            .search("Quinn")
            .index::<CustomerResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .assert_can_see_table_records([browser.id])
            .assert_can_not_see_table_records([buyer.id]);
        Ok(())
    }
    //#endregion tables/ternary-filter/6
}
