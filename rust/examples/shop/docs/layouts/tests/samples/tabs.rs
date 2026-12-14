//! The test samples of docs/rust/layouts/tabs.md.

mod testing {
    //#region layouts/tabs/10
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_needs_a_name(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::factory().create().await?;

        app.halogen()
            .update::<ProductResource>(
                &product.slug,
                FormData::new().set(Product::name, ""),
            )
            .acting_as(&admin)
            .await
            .assert_unprocessable()
            .assert_invalid(&["name"]);
        Ok(())
    }
    //#endregion layouts/tabs/10
}
