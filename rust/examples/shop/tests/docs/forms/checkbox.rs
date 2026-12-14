//! The test samples of docs/rust/forms/checkbox.md.

mod testing {
    //#region forms/checkbox/5
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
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
    async fn an_order_is_wrapped_as_a_gift(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;

        app.halogen()
            .update::<OrderResource>(
                &order.number,
                edit_of(&order).set(Order::gift_wrap, true),
            )
            .acting_as(&staff)
            .await
            .assert_redirect_contains("/edit");
        assert!(Order::find_or_fail(order.id).await?.gift_wrap);
        Ok(())
    }
    //#endregion forms/checkbox/5
}
