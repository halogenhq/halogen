//! The test samples of docs/rust/forms/toggle.md.

mod testing {
    //#region forms/toggle/8
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    /// The product's Edit form as it opens, with the fields that its save requires.
    fn edit_of(product: &Product) -> FormData<Product> {
        FormData::new()
            .set(Product::name, &product.name)
            .set(Product::slug, &product.slug)
            .set(Product::sku, &product.sku)
            .set(Product::price, product.price.clone())
            .set(Product::category_id, product.category_id)
    }

    #[laravel::test]
    async fn admins_feature_a_product(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::factory().create().await?;
        let featured = edit_of(&product).set(Product::featured, true);

        app.halogen()
            .update::<ProductResource>(&product.slug, featured)
            .acting_as(&admin)
            .await
            .assert_redirect_contains("/edit");
        assert!(Product::find_or_fail(product.id).await?.featured);
        Ok(())
    }
    //#endregion forms/toggle/8
}
