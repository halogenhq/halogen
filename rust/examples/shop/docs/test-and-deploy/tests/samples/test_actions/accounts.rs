//! Samples for docs/testing/actions-and-accounts.md.

mod pass_multi_factor_challenge {
    //#region test-and-deploy/test-actions/accounts-1
    use app::admin::resources::OrderResource;
    use app::models::User;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn staff_with_a_second_factor_reach_the_orders(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;

        app.halogen()
            .index::<OrderResource>()
            .acting_as_past_challenge(&staff)
            .await
            .assert_halogen()
            .component("Halogen/Resources/Index");
        Ok(())
    }
    //#endregion test-and-deploy/test-actions/accounts-1
}

mod test_guest_reaches {
    //#region test-and-deploy/test-actions/accounts-2
    use app::admin::resources::OrderResource;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_guest_is_sent_to_the_login(app: Application) -> laravel::Result<()> {
        app.halogen()
            .index::<OrderResource>()
            .await
            .assert_redirect_to("/admin/login");
        Ok(())
    }
    //#endregion test-and-deploy/test-actions/accounts-2
}
