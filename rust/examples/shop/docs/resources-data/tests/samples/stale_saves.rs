//! The test samples of docs/rust/resources/stale-saves.md.

mod test_conflicting_requests {
    //#region resources/stale-saves/4
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    /// The edit form's values for `order`, with `notes`.
    fn edit_of(order: &Order, notes: &str) -> FormData<Order> {
        FormData::new()
            .set(Order::number, order.number.clone())
            .set(Order::customer_id, order.customer_id)
            .set(Order::total, order.total.clone())
            .set(Order::shipping_country, order.shipping_country.clone())
            .set(Order::placed_at, order.placed_at)
            .set(Order::status, OrderStatus::Pending)
            .set(Order::notes, Some(notes.to_owned()))
    }

    #[laravel::test]
    async fn a_save_another_save_overtook_writes_nothing(
        app: Application,
    ) -> laravel::Result<()> {
        let olivia = User::factory().create().await?;
        let sam = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;
        let edit = app
            .halogen::<User>()
            .edit_url::<OrderResource>(&order.number);
        let opened = app
            .halogen()
            .edit::<OrderResource>(&order.number)
            .acting_as(&sam)
            .await
            .assert_halogen()
            .prop("record.version")
            .cloned()
            .expect("the edit page's record has a version");

        app.halogen()
            .update::<OrderResource>(
                &order.number,
                edit_of(&order, "Gift wrap").version(opened.clone()),
            )
            .acting_as(&olivia)
            .from(&edit)
            .await
            .assert_redirect_to(&edit);

        app.halogen()
            .update::<OrderResource>(
                &order.number,
                edit_of(&order, "Leave at the door").version(opened),
            )
            .acting_as(&sam)
            .from(&edit)
            .follow_redirects()
            .await
            .assert_halogen()
            .flash("conflict.theirs.notes", "Gift wrap");
        assert_eq!(
            Order::find_or_fail(order.id).await?.notes.as_deref(),
            Some("Gift wrap")
        );
        Ok(())
    }
    //#endregion resources/stale-saves/4
}
