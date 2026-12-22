//! Samples for docs/test-and-deploy/set-up-tests.md.

mod import_preludes {
    //#region test-and-deploy/set-up-tests/1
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
    //#endregion test-and-deploy/set-up-tests/1
}

mod make_user_each_role {
    //#region test-and-deploy/set-up-tests/5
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
    //#endregion test-and-deploy/set-up-tests/5
}

mod smoke_test_resource {
    //#region test-and-deploy/set-up-tests/smoke-tests-1
    use app::admin::resources::{OrderResource, ProductResource};
    use app::models::{Order, Product, User};
    use halogen::testing::assert_resource_smoke;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn admins_run_the_orders_that_staff_never_delete(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let staff = User::factory().staff().create().await?;
        let order = async || Order::factory().create().await;
        assert_resource_smoke::<OrderResource>(&app, &admin, [&staff], order).await
    }

    #[laravel::test]
    async fn admins_keep_the_products_that_staff_read(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let staff = User::factory().staff().create().await?;
        let product = async || Product::factory().create().await;
        assert_resource_smoke::<ProductResource>(&app, &admin, [&staff], product).await
    }
    //#endregion test-and-deploy/set-up-tests/smoke-tests-1
}

mod compare_resources_database {
    //#region test-and-deploy/set-up-tests/smoke-tests-5
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_doctor_finds_nothing(app: Application) {
        app.command("halogen:doctor --strict")
            .await
            .assert_successful();
    }
    //#endregion test-and-deploy/set-up-tests/smoke-tests-5
}
