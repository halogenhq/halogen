//! The test samples of docs/rust/layouts/fused-group.md.

mod testing {
    //#region layouts/fused-group/2
    use app::admin::resources::CustomerResource;
    use app::models::{Address, Customer, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::testing::prelude::*;

    /// The customer's Edit form as it opens, with the fields that its save requires.
    fn edit_of(customer: &Customer) -> FormData<Customer> {
        FormData::new()
            .set(Customer::name, &customer.name)
            .set(Customer::email, &customer.email)
            .set(Customer::country, &customer.country)
    }

    #[laravel::test]
    async fn an_address_needs_its_city(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let customer = Customer::query()
            .order_by(Customer::id)
            .first_or_fail()
            .await?;
        let address = Address {
            label: "Home".to_owned(),
            street: "1 Market Street".to_owned(),
            city: String::new(),
            postal_code: Some("94105".to_owned()),
            country: "United States".to_owned(),
            primary: true,
        };
        let input =
            edit_of(&customer).set(Customer::addresses, Some(Json(vec![address])));

        app.halogen()
            .update::<CustomerResource>(customer.id, input)
            .acting_as(&staff)
            .await
            .assert_unprocessable()
            .assert_invalid(&["addresses.0.city"]);
        Ok(())
    }
    //#endregion layouts/fused-group/2
}
