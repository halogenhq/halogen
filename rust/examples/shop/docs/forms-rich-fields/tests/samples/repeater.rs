//! The test samples of docs/rust/forms/repeater.md.

mod testing {
    //#region forms/repeater/32
    use app::admin::resources::CustomerResource;
    use app::models::{Address, Customer, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::testing::prelude::*;

    fn address(label: &str) -> Address {
        Address {
            label: label.to_owned(),
            street: "1 Market Street".to_owned(),
            city: "San Francisco".to_owned(),
            postal_code: None,
            country: "United States".to_owned(),
            primary: true,
        }
    }

    #[laravel::test]
    async fn one_address_is_primary(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let customer = Customer::factory().create().await?;
        let addresses = vec![address("Home"), address("Office")];

        app.halogen()
            .update::<CustomerResource>(
                customer.id,
                FormData::new().set(Customer::addresses, Some(Json(addresses))),
            )
            .acting_as(&staff)
            .await
            .assert_unprocessable()
            .assert_invalid(&["addresses.1.primary"]);
        Ok(())
    }
    //#endregion forms/repeater/32
}
