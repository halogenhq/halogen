//! The test samples of docs/rust/upgrade/0-4.md.

mod fields_are_named_by_column {
    //#region upgrade/0-4/test-kit-after
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_needs_a_sku(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;

        let page = app
            .halogen()
            .create::<ProductResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>();

        page.assert_form_field_visible(Product::sku);
        assert_eq!(page.form_field(Product::sku)["required"], true);
        Ok(())
    }
    //#endregion upgrade/0-4/test-kit-after
}
