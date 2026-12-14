//! The test samples of docs/rust/forms/tags-input.md.

mod testing {
    //#region forms/tags-input/12
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_tag_is_one_word(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let customer = Customer::factory().create().await?;
        let tags = vec!["vip".to_owned(), "two words".to_owned()];

        app.halogen()
            .update::<CustomerResource>(
                customer.id,
                FormData::new().set(Customer::tags, Some(Json(tags))),
            )
            .acting_as(&staff)
            .await
            .assert_unprocessable()
            .assert_invalid(&["tags.1"]);
        Ok(())
    }
    //#endregion forms/tags-input/12
}
