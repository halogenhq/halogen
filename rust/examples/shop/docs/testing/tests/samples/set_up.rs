//! The test samples of docs/rust/testing/set-up.md.

mod import_preludes {
    //#region testing/set-up/1
    use app::admin::resources::OrderResource;
    use app::models::User;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_team_opens_the_orders(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;

        app.halogen()
            .index::<OrderResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .component("Halogen/Resources/Index")
            .resource::<OrderResource>();
        Ok(())
    }
    //#endregion testing/set-up/1
}

mod make_user_each_role {
    //#region testing/set-up/5
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, User};
    use halogen::RecordAbility;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn staff_keep_the_customers_that_admins_delete(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let staff = User::factory().staff().create().await?;
        let customer = Customer::factory().create().await?;
        // The seed's customers come first, so the search finds this one.
        let panel = app.halogen().search(&customer.name);

        panel
            .index::<CustomerResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .assert_can_see_table_records([customer.id])
            .assert_record_forbidden(RecordAbility::Delete, customer.id);
        panel
            .index::<CustomerResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .assert_record_allowed(RecordAbility::Delete, customer.id);
        Ok(())
    }
    //#endregion testing/set-up/5
}
