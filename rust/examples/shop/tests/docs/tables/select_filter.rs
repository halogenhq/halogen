//! The test samples of docs/rust/tables/select-filter.md.

mod testing {
    //#region tables/select-filter/10
    use app::admin::resources::ProductResource;
    use app::models::{Category, Product, ProductStatus, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_catalog_lists_one_shelfs_drafts(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let audio = Category::factory().create().await?;
        let draft =
            create!(Product::factory() { category: &audio, status: ProductStatus::Draft })
                .await?;
        let active = create!(Product::factory() { category: &audio }).await?;

        app.halogen()
            .filter(Product::status, ProductStatus::Draft)
            .filter_relationship(Product::category, audio.id)
            .index::<ProductResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .assert_count_table_records(1)
            .assert_can_see_table_records([&draft.slug])
            .assert_can_not_see_table_records([&active.slug]);
        Ok(())
    }
    //#endregion tables/select-filter/10
}
