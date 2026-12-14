//! The test samples of docs/rust/forms/checkbox-list.md.

mod testing {
    //#region forms/checkbox-list/11
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, Newsletter, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn customers_choose_their_newsletters(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let input = FormData::new()
            .set(Customer::name, "Ada Lovelace")
            .set(Customer::email, "ada@example.com")
            .set(Customer::country, "United Kingdom")
            .set(Customer::newsletters, Some(Json(vec![Newsletter::Offers])));

        app.halogen()
            .store::<CustomerResource>(input)
            .acting_as(&staff)
            .await
            .assert_redirect_contains("/edit");
        let customer = Customer::first_where(Customer::email.eq("ada@example.com"))
            .await?
            .expect("the customer is created");
        assert_eq!(customer.newsletters, Some(Json(vec![Newsletter::Offers])));
        Ok(())
    }
    //#endregion forms/checkbox-list/11
}
