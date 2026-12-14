//! The test samples of docs/rust/layouts/section-and-fieldset.md.

mod testing {
    //#region layouts/section-and-fieldset/16
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_status_saves_alone(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;

        app.halogen()
            .query([("_section", 1)])
            .update::<OrderResource>(
                &order.number,
                FormData::new().set(Order::status, OrderStatus::Processing),
            )
            .acting_as(&staff)
            .await
            .assert_redirect_contains("/edit");
        app.assert_database_has(
            "orders",
            json!({ "id": order.id, "status": "processing" }),
        )
        .await;
        Ok(())
    }
    //#endregion layouts/section-and-fieldset/16
}
