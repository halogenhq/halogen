//! The test samples of docs/rust/infolists/text-entry.md.

mod testing {
    //#region infolists/text-entry/38
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_shows_its_name(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product =
            create!(Product::factory() { name: "Aria Wireless Headphones" }).await?;

        app.halogen()
            .show::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>()
            .assert_infolist_entry_state(Product::name, "Aria Wireless Headphones");
        Ok(())
    }
    //#endregion infolists/text-entry/38
}
