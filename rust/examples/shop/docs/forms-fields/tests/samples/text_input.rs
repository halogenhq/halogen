//! The test samples of docs/rust/forms/text-input.md.

mod testing {
    //#region forms/text-input/36
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_name_is_saved_without_its_spaces(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;

        app.halogen()
            .store::<CustomerResource>(
                FormData::new()
                    .set(Customer::name, "  Ada Lovelace  ")
                    .set(Customer::email, "ada@example.com")
                    .set(Customer::country, "United Kingdom"),
            )
            .acting_as(&staff)
            .await
            .assert_redirect_contains("/edit");
        app.assert_database_has("customers", json!({ "name": "Ada Lovelace" }))
            .await;
        Ok(())
    }
    //#endregion forms/text-input/36
}
