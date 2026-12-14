//! The test samples of docs/rust/forms/date-range-picker.md.

mod testing {
    //#region forms/date-range-picker/13
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;
    use laravel::time::{Timestamp, ToSpan};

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
    async fn a_sale_ends_after_it_starts(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::query()
            .order_by(Product::id)
            .first_or_fail()
            .await?;
        let starts = Timestamp::now() + 48.hours();
        let backwards = edit_of(&product)
            .set(Product::sale_starts_at, starts)
            .set(Product::sale_ends_at, starts - 1.hours());

        app.halogen()
            .update::<ProductResource>(&product.slug, backwards)
            .acting_as(&admin)
            .submitted_from(&app.halogen().edit_url::<ProductResource>(&product.slug))
            .await
            .assert_redirect_back_with_errors(&["sale_ends_at"]);
        let saved = Product::find_or_fail(product.id).await?;
        assert_eq!((saved.sale_starts_at, saved.sale_ends_at), (None, None));
        Ok(())
    }
    //#endregion forms/date-range-picker/13
}
