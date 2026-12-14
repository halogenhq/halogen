//! The test samples of docs/rust/tables/filter-basics.md.

mod testing {
    //#region tables/filter-basics/3
    use app::admin::resources::ProductResource;
    use app::models::{Category, Product, ProductStatus, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_catalog_filters_by_status_and_category(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let audio = Category::factory().create().await?;
        let aria =
            create!(Product::factory() { category: &audio, status: ProductStatus::Active })
                .await?;
        let draft =
            create!(Product::factory() { category: &audio, status: ProductStatus::Draft })
                .await?;
        let elsewhere = Product::factory().create().await?;

        app.halogen()
            .filter(Product::status, ProductStatus::Active)
            .filter_relationship(Product::category, audio.id)
            .index::<ProductResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .resource::<ProductResource>()
            .assert_table_filter_exists("status")
            .assert_can_see_table_records([&aria.slug])
            .assert_can_not_see_table_records([&draft.slug, &elsewhere.slug]);
        Ok(())
    }
    //#endregion tables/filter-basics/3
}
