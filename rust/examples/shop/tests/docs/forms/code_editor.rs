//! The test samples of docs/rust/forms/code-editor.md.

mod testing {
    //#region forms/code-editor/4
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
    async fn structured_data_is_json(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::query()
            .order_by(Product::id)
            .first_or_fail()
            .await?;
        let input = edit_of(&product)
            .set(Product::structured_data, Some("{ unclosed".to_owned()));

        app.halogen()
            .update::<ProductResource>(&product.slug, input)
            .acting_as(&admin)
            .await
            .assert_unprocessable()
            .assert_invalid(&["structured_data"]);
        Ok(())
    }
    //#endregion forms/code-editor/4
}
