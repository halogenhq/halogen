//! The samples of docs/users/authorization.md.

mod test_public_protected_endpoints {
    use users_and_access::authorization::declare_guest_readable_policies::CatalogResource;

    //#region users-and-access/authorization/guest-access-3
    use app::admin::resources::OrderResource;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    fn with_guests() -> Application {
        app::testing::create_with(
            app::admin::panel()
                .guest_access()
                .resource::<CatalogResource>(),
        )
    }

    #[laravel::test(app = with_guests)]
    async fn guests_read_the_catalog_alone(app: Application) -> laravel::Result<()> {
        app.halogen().index::<CatalogResource>().await.assert_ok();
        app.halogen()
            .index::<OrderResource>()
            .await
            .assert_redirect_to("/admin/login");
        Ok(())
    }
    //#endregion users-and-access/authorization/guest-access-3
}
