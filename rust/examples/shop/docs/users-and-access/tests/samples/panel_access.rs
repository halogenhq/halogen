//! The test samples of docs/rust/users-and-access/panel-access.md.

mod test_direct_requests {
    //#region users-and-access/panel-access/7
    use app::admin::resources::OrderResource;
    use app::models::User;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_whole_team_opens_the_panel(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;

        app.halogen()
            .index::<OrderResource>()
            .acting_as(&staff)
            .await
            .assert_ok();
        app.halogen()
            .index::<OrderResource>()
            .await
            .assert_redirect_to("/admin/login");
        Ok(())
    }
    //#endregion users-and-access/panel-access/7
}
