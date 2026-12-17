//! The test sample of docs/rust/resources/lenses.md.

mod test_the_lens {
    //#region resources/lenses/2
    use app::admin::resources::CategoryResource;
    use app::models::{Product, User};
    use app::policies::AdminPolicy;
    use halogen::Panel;
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::model::create;
    use laravel::testing::prelude::*;
    use resources_data::lenses::list_low_stock::ProductResource;

    /// The shop's panel with the page's catalog. A test of the app's own panel leaves out
    /// `app = ..`, and `#[laravel::test]` serves its app.
    fn with_low_stock() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ProductResource>()
            .resource::<CategoryResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_low_stock)]
    async fn the_low_stock_lens_lists_the_products_to_restock(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let low = create!(Product::factory() { stock: 9 }).await?;
        let enough = create!(Product::factory() { stock: 10 }).await?;

        app.halogen()
            .lens("low-stock")
            .index::<ProductResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .assert_can_see_table_records([&low.slug])
            .assert_can_not_see_table_records([&enough.slug]);
        Ok(())
    }
    //#endregion resources/lenses/2
}
