//! The test samples of docs/rust/forms/key-value.md.

mod testing {
    //#region forms/key-value/4
    use std::collections::BTreeMap;

    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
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
    async fn specifications_are_saved(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::query()
            .order_by(Product::id)
            .first_or_fail()
            .await?;
        let specifications = BTreeMap::from([
            ("Battery".to_owned(), "30 hours".to_owned()),
            ("Weight".to_owned(), "250 g".to_owned()),
        ]);
        let input = edit_of(&product)
            .set(Product::specifications, Some(Json(specifications.clone())));

        app.halogen()
            .update::<ProductResource>(&product.slug, input)
            .acting_as(&admin)
            .await
            .assert_redirect_contains("/edit");
        let saved = Product::find_or_fail(product.id).await?;
        assert_eq!(saved.specifications, Some(Json(specifications)));
        Ok(())
    }
    //#endregion forms/key-value/4
}
