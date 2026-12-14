//! The test samples of docs/rust/tables/trashed-filter.md.

mod testing {
    //#region tables/trashed-filter/4
    use app::admin::resources::CategoryResource;
    use app::docs::tables::trashed_filter::usage::ProductResource;
    use app::models::{Product, User};
    use app::policies::AdminPolicy;
    use halogen::Panel;
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    /// The shop's panel with the page's catalog, which keeps the products it deletes.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_trash() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ProductResource>()
            .resource::<CategoryResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_trash)]
    async fn the_trash_lists_the_deleted_products_alone(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let deleted =
            create!(Product::factory() { deleted_at: Some(laravel::now().timestamp()) })
                .await?;
        let kept = Product::factory().create().await?;

        app.halogen()
            .query([("filter[trashed]", "0")])
            .index::<ProductResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .assert_can_see_table_records([&deleted.slug])
            .assert_can_not_see_table_records([&kept.slug]);
        Ok(())
    }
    //#endregion tables/trashed-filter/4
}
