//! The test samples of docs/rust/forms/field-basics.md.

mod testing {
    //#region forms/field-basics/32
    use app::admin::resources::ProductResource;
    use app::models::{Category, Product, User};
    use halogen::testing::prelude::*;
    use laravel::numeric::Decimal;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_needs_a_sku(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let category = Category::factory().create().await?;

        app.halogen()
            .store::<ProductResource>(
                FormData::new()
                    .set(Product::name, "Aria headphones")
                    .set(Product::slug, "aria-headphones")
                    .set(Product::price, "129.00".parse::<Decimal>().unwrap())
                    .set(Product::category_id, category.id),
            )
            .acting_as(&admin)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid(&["sku"]);
        Ok(())
    }
    //#endregion forms/field-basics/32
}
