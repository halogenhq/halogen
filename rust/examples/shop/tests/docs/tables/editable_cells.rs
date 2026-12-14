//! The test samples of docs/rust/tables/editable-cells.md.

mod test_cells_write {
    //#region tables/editable-cells/5
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn staff_can_not_feature_a_product(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let product = Product::factory().create().await?;

        app.halogen()
            .update_column::<ProductResource, _>(&product.slug, Product::featured, true)
            .acting_as(&staff)
            .await
            .assert_forbidden();
        Ok(())
    }
    //#endregion tables/editable-cells/5
}
