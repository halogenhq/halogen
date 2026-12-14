//! The test samples of docs/rust/forms/drafts-and-autosave.md.

mod test_autosave {
    //#region forms/drafts-and-autosave/4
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
    async fn an_autosave_keeps_the_description(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::factory().create().await?;
        let description = "<p>Closed-back, 40 hours a charge.</p>";

        app.halogen()
            .autosave::<ProductResource>(
                &product.slug,
                edit_of(&product).set(Product::description, Some(description.to_owned())),
            )
            .acting_as(&admin)
            .await
            .assert_redirect_contains("/edit");
        let product = Product::find(product.id).await?.expect("the product");
        assert_eq!(product.description.as_deref(), Some(description));
        Ok(())
    }
    //#endregion forms/drafts-and-autosave/4
}
