//! The test samples of docs/rust/forms/date-time-picker.md.

mod testing {
    //#region forms/date-time-picker/13
    use app::admin::resources::OrderResource;
    use app::models::{Customer, Order, User};
    use halogen::testing::prelude::*;
    use laravel::numeric::Decimal;
    use laravel::testing::prelude::*;
    use laravel::time::{Timestamp, ToSpan};

    #[laravel::test]
    async fn an_order_cant_be_placed_tomorrow(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let customer = Customer::factory().create().await?;
        let input = FormData::new()
            .set(Order::number, "10500")
            .set(Order::customer_id, customer.id)
            .set(Order::total, Decimal::from(120))
            .set(Order::shipping_country, "Canada")
            .set(Order::placed_at, Timestamp::now() + 24.hours());

        app.halogen()
            .store::<OrderResource>(input)
            .acting_as(&staff)
            .submitted_from(&app.halogen().create_url::<OrderResource>())
            .await
            .assert_redirect_back_with_errors(&["placed_at"]);
        Ok(())
    }
    //#endregion forms/date-time-picker/13
}
