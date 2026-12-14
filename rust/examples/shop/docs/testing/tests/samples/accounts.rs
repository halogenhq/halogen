//! The test samples of docs/rust/testing/accounts.md.

mod pass_multi_factor_challenge {
    //#region testing/accounts/1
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
            .acting_as(&staff)
            .with_multi_factor_challenge_passed(&staff)
            .await
            .assert_halogen()
            .component("Halogen/Resources/Index");
        Ok(())
    }
    //#endregion testing/accounts/1
}

mod test_guest_reaches {
    //#region testing/accounts/2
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
    //#endregion testing/accounts/2
}
