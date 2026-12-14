//! The test samples of docs/rust/infolists/code-entry.md.

mod testing {
    //#region infolists/code-entry/2
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_shows_its_structured_data(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = create!(Product::factory() {
            structured_data: Some("{}".to_owned()),
        })
        .await?;

        app.halogen()
            .show::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .reload_only(&["lazyEntries.search-engines"])
            .await
            .equals("lazyEntries.search-engines.values.structured_data", "{}");
        Ok(())
    }
    //#endregion infolists/code-entry/2
}
