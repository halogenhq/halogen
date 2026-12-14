//! The test samples of docs/rust/layouts/grid-and-flex.md.

mod testing {
    //#region layouts/grid-and-flex/5
    use app::admin::resources::ProductResource;
    use app::models::User;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_product_form_opens(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;

        app.halogen()
            .create::<ProductResource>()
            .acting_as(&admin)
            .await
            .assert_ok();
        Ok(())
    }
    //#endregion layouts/grid-and-flex/5
}
