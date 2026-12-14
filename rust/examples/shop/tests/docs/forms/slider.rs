//! The test samples of docs/rust/forms/slider.md.

mod testing {
    //#region forms/slider/5
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    /// The customer's Edit form as it opens, with the fields that its save requires.
    fn edit_of(customer: &Customer) -> FormData<Customer> {
        FormData::new()
            .set(Customer::name, &customer.name)
            .set(Customer::email, &customer.email)
            .set(Customer::phone, customer.phone.clone())
            .set(Customer::country, &customer.country)
    }

    #[laravel::test]
    async fn discounts_stop_at_thirty_percent(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let customer = Customer::query()
            .order_by(Customer::id)
            .first_or_fail()
            .await?;
        let half_off = edit_of(&customer).set(Customer::discount, 50);

        app.halogen()
            .update::<CustomerResource>(customer.id, half_off)
            .acting_as(&staff)
            .submitted_from(&app.halogen().edit_url::<CustomerResource>(customer.id))
            .await
            .assert_redirect_back_with_errors(&["discount"]);
        assert_eq!(
            Customer::find_or_fail(customer.id).await?.discount,
            customer.discount
        );
        Ok(())
    }
    //#endregion forms/slider/5
}
