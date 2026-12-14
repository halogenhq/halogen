//! The test samples of docs/rust/tables/text-input-column.md.

mod testing {
    //#region tables/text-input-column/10
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_stock_count_is_never_negative(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = create!(Product::factory() { stock: 12 }).await?;

        app.halogen()
            .update_column::<ProductResource, _>(&product.slug, Product::stock, -3)
            .acting_as(&admin)
            .from("/admin/products")
            .await
            .assert_invalid(&["stock"]);
        assert_eq!(Product::find_or_fail(product.id).await?.stock, 12);
        Ok(())
    }
    //#endregion tables/text-input-column/10
}
