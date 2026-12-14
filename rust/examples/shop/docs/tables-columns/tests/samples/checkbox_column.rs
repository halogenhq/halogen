//! The test samples of docs/rust/tables/checkbox-column.md.

mod testing {
    //#region tables/checkbox-column/5
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_staff_cant_feature_a_product(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let product = Product::factory().create().await?;

        app.halogen()
            .update_column::<ProductResource, _>(&product.slug, Product::featured, true)
            .acting_as(&staff)
            .await
            .assert_forbidden();
        assert!(!Product::find_or_fail(product.id).await?.featured);
        Ok(())
    }
    //#endregion tables/checkbox-column/5
}
