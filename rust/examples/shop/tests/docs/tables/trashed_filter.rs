//! The test samples of docs/rust/tables/trashed-filter.md.

mod testing {
    use app::admin::resources::CategoryResource;
    use app::docs::tables::trashed_filter::usage::ProductResource;
    use app::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;

    /// The shop's panel with the page's catalog, which keeps the products it deletes.
    fn with_trash() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ProductResource>()
            .resource::<CategoryResource>();
        app::testing::create_with(panel)
    }

    //#region tables/trashed-filter/4
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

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
