//! The test samples of docs/rust/infolists/icon-entry.md.

mod testing {
    //#region infolists/icon-entry/12
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_shows_its_featured(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = create!(Product::factory() {
            featured: true,
        })
        .await?;

        app.halogen()
            .show::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>()
            .assert_infolist_entry_state(Product::featured, true);
        Ok(())
    }
    //#endregion infolists/icon-entry/12
}
