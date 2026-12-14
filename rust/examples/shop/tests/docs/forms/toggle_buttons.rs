//! The test samples of docs/rust/forms/toggle-buttons.md.

mod testing {
    //#region forms/toggle-buttons/15
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    /// The order's Edit form as it opens, with the fields that its save requires.
    fn edit_of(order: &Order) -> FormData<Order> {
        FormData::new()
            .set(Order::number, &order.number)
            .set(Order::customer_id, order.customer_id)
            .set(Order::total, order.total.clone())
            .set(Order::shipping_country, &order.shipping_country)
            .set(Order::placed_at, order.placed_at)
    }

    #[laravel::test]
    async fn the_team_moves_an_order_on(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;
        let processing = edit_of(&order).set(Order::status, OrderStatus::Processing);

        app.halogen()
            .update::<OrderResource>(&order.number, processing)
            .acting_as(&staff)
            .await
            .assert_redirect_contains("/edit");
        assert_eq!(
            Order::find_or_fail(order.id).await?.status,
            OrderStatus::Processing
        );
        Ok(())
    }
    //#endregion forms/toggle-buttons/15
}
