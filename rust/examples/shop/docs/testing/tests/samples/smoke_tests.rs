//! The test samples of docs/rust/testing/smoke-tests.md.

mod smoke_test_resource {
    //#region testing/smoke-tests/1
    use app::admin::resources::{OrderResource, ProductResource};
    use app::models::{Order, Product, User};
    use halogen::testing::assert_resource_smoke;
    use halogen::testing::prelude::*;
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
    //#endregion testing/smoke-tests/1
}

mod compare_resources_database {
    //#region testing/smoke-tests/5
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_doctor_finds_nothing(app: Application) {
        app.command("halogen:doctor --strict")
            .await
            .assert_successful();
    }
    //#endregion testing/smoke-tests/5
}
