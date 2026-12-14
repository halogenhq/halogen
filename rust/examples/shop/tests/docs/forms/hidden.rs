//! The test samples of docs/rust/forms/hidden.md.

mod testing {
    //#region forms/hidden/4
    use app::admin::resources::OrderResource;
    use app::models::{Customer, Order, User};
    use halogen::testing::prelude::*;
    use laravel::numeric::Decimal;
    use laravel::testing::prelude::*;
    use laravel::time::Timestamp;

    #[laravel::test]
    async fn an_order_records_who_took_it(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let staff = User::factory().staff().create().await?;
        let customer = Customer::factory().create().await?;
        let input = FormData::new()
            .set(Order::number, "10500")
            .set(Order::customer_id, customer.id)
            .set(Order::total, Decimal::from(120))
            .set(Order::shipping_country, "Canada")
            .set(Order::placed_at, Timestamp::now())
            .set(Order::user_id, admin.id);

        app.halogen()
            .store::<OrderResource>(input)
            .acting_as(&staff)
            .await
            .assert_redirect_contains("/edit");
        let order = Order::first_where(Order::number.eq("10500"))
            .await?
            .expect("the order is created");
        assert_eq!(order.user_id, Some(staff.id));
        Ok(())
    }
    //#endregion forms/hidden/4
}
