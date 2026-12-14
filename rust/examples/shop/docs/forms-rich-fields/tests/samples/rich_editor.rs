//! The test samples of docs/rust/forms/rich-editor.md.

mod testing {
    //#region forms/rich-editor/17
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
    async fn a_description_keeps_no_script(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::factory().create().await?;

        app.halogen()
            .update::<ProductResource>(
                &product.slug,
                edit_of(&product).set(
                    Product::description,
                    Some("<p>Plays loud.</p><script>alert(1)</script>".to_owned()),
                ),
            )
            .acting_as(&admin)
            .await
            .assert_redirect_contains("/edit");
        app.assert_database_has(
            "products",
            json!({ "id": product.id, "description": "<p>Plays loud.</p>" }),
        )
        .await;
        Ok(())
    }
    //#endregion forms/rich-editor/17
}
