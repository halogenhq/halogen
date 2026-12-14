//! The test samples of docs/rust/actions/write-an-action.md.

mod test_sample {
    //#region actions/write-an-action/5
    use app::admin::actions::MarkAsShipped;
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::Status;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn staff_ship_an_open_order(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;

        app.halogen()
            .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
            .acting_as(&staff)
            .from(&app.halogen().index_url::<OrderResource>())
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(
                Status::Success,
                &format!("Order #{} shipped.", order.number),
            );
        Ok(())
    }
    //#endregion actions/write-an-action/5
}
