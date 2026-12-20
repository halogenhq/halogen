//! The test samples of docs/rust/infolists/progress-entry.md.

mod testing {
    //#region infolists/progress-entry/8
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_shows_its_stock(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = create!(Product::factory() { stock: 64 }).await?;

        app.halogen()
            .show::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>()
            .assert_infolist_entry_state(Product::stock, 64);
        Ok(())
    }
    //#endregion infolists/progress-entry/8
}
