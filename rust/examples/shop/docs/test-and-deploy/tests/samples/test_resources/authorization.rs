//! Samples for docs/test-and-deploy/test-resources.md.

mod log_each_role {
    //#region test-and-deploy/test-resources/authorization-1
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::Status;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn staff_read_the_catalog_and_change_nothing(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let product = create!(Product::factory() { name: "Cedar bedside lamp" }).await?;
        let panel = app.halogen();
        let products = panel.index_url::<ProductResource>();

        panel
            .clone()
            .search("Cedar")
            .index::<ProductResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .assert_can_see_table_records([&product.slug])
            .equals("canCreate", false);
        panel
            .edit::<ProductResource>(&product.slug)
            .acting_as(&staff)
            .await
            .assert_forbidden();

        let renamed = FormData::new().set(Product::name, "Renamed");
        panel
            .update::<ProductResource>(&product.slug, renamed)
            .acting_as(&staff)
            .from(&products)
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Danger, "Only an admin changes the catalog.");
        assert_eq!(Product::find_or_fail(product.id).await?.name, product.name);
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/authorization-1
}
