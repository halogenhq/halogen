//! The test samples of docs/rust/layouts/wizard.md.

mod testing {
    //#region layouts/wizard/4
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_customer_step_needs_a_customer(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;

        app.halogen()
            .store::<OrderResource>(
                FormData::new().set(Order::shipping_country, "Iceland"),
            )
            .header("precognition", "true")
            .header("precognition-validate-only", "customer_id,shipping_country")
            .acting_as(&staff)
            .await
            .assert_unprocessable()
            .assert_invalid(&["customer_id"]);
        app.assert_database_missing("orders", json!({ "shipping_country": "Iceland" }))
            .await;
        Ok(())
    }
    //#endregion layouts/wizard/4
}
