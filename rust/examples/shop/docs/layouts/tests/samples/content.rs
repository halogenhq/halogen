//! The test samples of docs/rust/layouts/content.md.

mod testing {
    //#region layouts/content/13
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn an_order_form_opens(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;

        app.halogen()
            .edit::<OrderResource>(&order.number)
            .acting_as(&staff)
            .await
            .assert_ok();
        Ok(())
    }
    //#endregion layouts/content/13
}
