//! The test samples of docs/rust/forms/file-upload.md.

mod testing {
    //#region forms/file-upload/7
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
    async fn a_product_keeps_its_own_manual(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::query()
            .order_by(Product::id)
            .first_or_fail()
            .await?;
        let stolen = edit_of(&product).set(Product::manual, "manuals/someone-elses.pdf");

        app.halogen()
            .update::<ProductResource>(&product.slug, stolen)
            .acting_as(&admin)
            .submitted_from(&app.halogen().edit_url::<ProductResource>(&product.slug))
            .await
            .assert_redirect_back_with_errors(&["manual"]);
        assert!(Product::find_or_fail(product.id).await?.manual.is_none());
        Ok(())
    }
    //#endregion forms/file-upload/7
}
