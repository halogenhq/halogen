//! The test samples of docs/rust/forms/radio.md.

mod testing {
    //#region forms/radio/12
    use app::admin::resources::OrderResource;
    use app::models::{Order, ShippingMethod, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn orders_ship_by_the_shops_methods(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;

        app.halogen()
            .update_raw::<OrderResource>(
                &order.number,
                json!({ "shipping_method": "drone" }),
            )
            .acting_as(&staff)
            .submitted_from(&app.halogen().edit_url::<OrderResource>(&order.number))
            .await
            .assert_redirect_back_with_errors(&["shipping_method"]);
        let order = Order::find_or_fail(order.id).await?;
        assert_eq!(order.shipping_method, ShippingMethod::Standard);
        Ok(())
    }
    //#endregion forms/radio/12
}
