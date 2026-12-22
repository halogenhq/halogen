//! The samples of docs/getting-started/tutorial-ship.md.

mod each_built_resource_has {
    //#region getting-started/tutorial-ship/tests-2
    //! Each resource walked through its list, pages and writes by an admin, who holds
    //! every ability, and refused to the staff where its policy keeps them out: the
    //! catalog's writes and every delete.

    use app::admin::resources::{
        CategoryResource, CustomerResource, OrderItemResource, OrderResource,
        ProductResource,
    };
    use app::models::{Category, Customer, Order, OrderItem, Product, User};
    use halogen::testing::assert_resource_smoke;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn admins_run_the_orders_that_staff_never_delete(
        app: Application,
    ) -> laravel::Result<()> {
        let (admin, staff) = (
            User::factory().create().await?,
            User::factory().staff().create().await?,
        );
        assert_resource_smoke::<OrderResource>(&app, &admin, [&staff], async || {
            Order::factory().create().await
        })
        .await
    }

    #[laravel::test]
    async fn admins_run_the_customers_that_staff_never_delete(
        app: Application,
    ) -> laravel::Result<()> {
        let (admin, staff) = (
            User::factory().create().await?,
            User::factory().staff().create().await?,
        );
        assert_resource_smoke::<CustomerResource>(&app, &admin, [&staff], async || {
            Customer::factory().create().await
        })
        .await
    }

    #[laravel::test]
    async fn admins_keep_the_products_that_staff_read(
        app: Application,
    ) -> laravel::Result<()> {
        let (admin, staff) = (
            User::factory().create().await?,
            User::factory().staff().create().await?,
        );
        assert_resource_smoke::<ProductResource>(&app, &admin, [&staff], async || {
            Product::factory().create().await
        })
        .await
    }

    #[laravel::test]
    async fn admins_keep_the_categories_that_staff_read(
        app: Application,
    ) -> laravel::Result<()> {
        let (admin, staff) = (
            User::factory().create().await?,
            User::factory().staff().create().await?,
        );
        assert_resource_smoke::<CategoryResource>(&app, &admin, [&staff], async || {
            Category::factory().create().await
        })
        .await
    }

    #[laravel::test]
    async fn the_team_keeps_the_orders_lines(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        assert_resource_smoke::<OrderItemResource>(&app, &admin, [], async || {
            OrderItem::factory().create().await
        })
        .await
    }
    //#endregion getting-started/tutorial-ship/tests-2
}
