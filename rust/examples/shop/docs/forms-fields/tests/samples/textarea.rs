//! The test samples of docs/rust/forms/textarea.md.

mod testing {
    //#region forms/textarea/13
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn notes_keep_their_line_breaks(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;

        app.halogen()
            .update::<OrderResource>(
                &order.number,
                FormData::new()
                    .set(Order::number, order.number.clone())
                    .set(Order::customer_id, order.customer_id)
                    .set(Order::total, order.total)
                    .set(Order::shipping_country, order.shipping_country.clone())
                    .set(Order::placed_at, order.placed_at)
                    .set(Order::notes, Some("  Gift wrap.\nRing twice.  ".to_owned())),
            )
            .acting_as(&staff)
            .await
            .assert_redirect_contains("/edit");
        let order = Order::find(order.id).await?.expect("the order");
        assert_eq!(order.notes.as_deref(), Some("Gift wrap.\nRing twice."));
        Ok(())
    }
    //#endregion forms/textarea/13
}
