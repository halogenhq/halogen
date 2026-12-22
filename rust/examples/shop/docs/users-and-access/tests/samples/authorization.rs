//! The samples of docs/users-and-access/authorization.md.

mod test_public_protected_endpoints {
    //#region users-and-access/authorization/guest-access-3
    use app::admin::resources::OrderResource;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn guests_never_see_the_orders(app: Application) -> laravel::Result<()> {
        app.halogen()
            .index::<OrderResource>()
            .await
            .assert_redirect_to("/admin/login");
        Ok(())
    }
    //#endregion users-and-access/authorization/guest-access-3
}
