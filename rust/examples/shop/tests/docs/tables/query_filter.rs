//! The test samples of docs/rust/tables/query-filter.md.

mod testing {
    //#region tables/query-filter/6
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn low_stock_lists_the_products_to_reorder(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let short = create!(Product::factory() { name: "Trail lamp", stock: 3 }).await?;
        let stocked =
            create!(Product::factory() { name: "Trail lantern", stock: 40 }).await?;

        app.halogen()
            .filter_named("low_stock", true)
            .search("Trail")
            .index::<ProductResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .assert_can_see_table_records([&short.slug])
            .assert_can_not_see_table_records([&stocked.slug]);
        Ok(())
    }
    //#endregion tables/query-filter/6
}
