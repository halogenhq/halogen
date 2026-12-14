//! The test samples of docs/rust/forms/form-actions.md.

mod testing {
    //#region forms/form-actions/6
    use app::admin::actions::UseCustomerCountry;
    use app::admin::resources::OrderResource;
    use app::models::{Customer, Order, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn an_order_ships_to_its_customer(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let customer = create!(Customer::factory() { country: "Portugal" }).await?;

        app.halogen()
            .call_form_action::<OrderResource, UseCustomerCountry>(
                FormData::new().set(Order::customer_id, customer.id),
            )
            .acting_as(&staff)
            .await
            .assert_set(Order::shipping_country, "Portugal");

        app.halogen()
            .call_form_action::<OrderResource, UseCustomerCountry>(FormData::new())
            .acting_as(&staff)
            .await
            .assert_unprocessable();
        Ok(())
    }
    //#endregion forms/form-actions/6
}
