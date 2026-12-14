//! The test samples of docs/rust/tables/toggle-column.md.

mod testing {
    //#region tables/toggle-column/7
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::Status;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn an_admin_features_a_product_from_the_list(
        app: Application,
    ) -> laravel::Result<()> {
        let (admin, staff) = (
            User::factory().create().await?,
            User::factory().staff().create().await?,
        );
        let product = Product::factory().create().await?;

        app.halogen()
            .update_column::<ProductResource, _>(&product.slug, Product::featured, true)
            .acting_as(&admin)
            .from("/admin/products")
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, "Product saved");
        assert!(Product::find_or_fail(product.id).await?.featured);

        app.halogen()
            .update_column::<ProductResource, _>(&product.slug, Product::featured, false)
            .acting_as(&staff)
            .await
            .assert_forbidden();
        Ok(())
    }
    //#endregion tables/toggle-column/7
}
