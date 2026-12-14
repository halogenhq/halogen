//! The test samples of docs/rust/forms/time-picker.md.

mod testing {
    //#region forms/time-picker/8
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;
    use laravel::time::civil;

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
    async fn couriers_deliver_by_day_on_the_half_hour(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;
        let edit = app.halogen().edit_url::<OrderResource>(&order.number);
        let deliver_after = |time| {
            app.halogen()
                .update::<OrderResource>(
                    &order.number,
                    edit_of(&order).set(Order::deliver_after, time),
                )
                .acting_as(&staff)
                .submitted_from(&edit)
        };

        deliver_after(civil::time(22, 0, 0, 0))
            .await
            .assert_redirect_back_with_errors(&["deliver_after"]);
        deliver_after(civil::time(18, 15, 0, 0))
            .await
            .assert_redirect_back_with_errors(&["deliver_after"]);
        deliver_after(civil::time(18, 30, 0, 0))
            .await
            .assert_redirect_back_without_errors();
        let saved = Order::find_or_fail(order.id).await?;
        assert_eq!(saved.deliver_after, Some(civil::time(18, 30, 0, 0)));
        Ok(())
    }
    //#endregion forms/time-picker/8
}
