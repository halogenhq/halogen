//! The test samples of docs/resources/activity-log.md.

mod record_background_work {
    //#region resources/activity-log/7
    use halogen::activity_log::NewActivity;
    use halogen::events::{ACTOR, Origin, PANEL};
    use halogen::json::Value;
    use halogen::store::ActivityLogStore;
    use laravel::queue::{Queueable, job};

    use crate::models::{ActivityEntry, Product};

    /// Records that the storefront search index needs this product.
    #[derive(Queueable)]
    pub struct RequestProductIndex {
        pub product_id: i64,
    }

    #[job]
    impl RequestProductIndex {
        async fn handle(self) -> laravel::Result<()> {
            let product = Product::find(self.product_id).await?;
            ActivityEntry::record(NewActivity {
                user: laravel::context::get_hidden::<Value>(ACTOR).unwrap_or_default(),
                origin: Origin::current(),
                panel: laravel::context::get_hidden::<String>(PANEL).unwrap_or_default(),
                resource: Some("products".to_owned()),
                record_key: Some(self.product_id.to_string()),
                record_title: product.map(|product| product.name),
                event: "index_requested".to_owned(),
                batch: None,
                tenant: None,
                changes: Vec::new(),
                restored_from: None,
            })
            .await
        }
    }
    //#endregion resources/activity-log/7
}

mod prune_verify_history {
    //#region resources/activity-log/8
    use laravel::schedule::{self, Schedule};

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule.command("halogen:prune").hourly();
    }
    //#endregion resources/activity-log/8
}

mod prune_verify_history_2 {
    //#region resources/activity-log/9
    use app::admin::resources::OrderResource;
    use app::models::{ActivityEntry, Order, User};
    use halogen::events::Origin;
    use halogen::testing::ActivityEvent;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    /// The shop's panel with an activity log.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_activity_log() -> Application {
        app::testing::create_with(app::admin::panel().activity_log::<ActivityEntry>())
    }

    /// The order's Edit form as it opens, with the fields that its save requires.
    fn edit_of(order: &Order) -> FormData<Order> {
        FormData::new()
            .set(Order::number, &order.number)
            .set(Order::customer_id, order.customer_id)
            .set(Order::total, order.total.clone())
            .set(Order::shipping_country, &order.shipping_country)
            .set(Order::placed_at, order.placed_at)
    }

    #[laravel::test(app = with_activity_log)]
    async fn a_new_country_is_in_the_orders_history(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = create!(Order::factory() { shipping_country: "Mexico" }).await?;
        let input = edit_of(&order).set(Order::shipping_country, "Canada");

        app.halogen()
            .update::<OrderResource>(&order.number, input)
            .acting_as(&staff)
            .await
            .assert_redirect_contains("/edit");
        app.halogen()
            .assert_activity_logged::<OrderResource>(&order.id, |entry| {
                entry.event == ActivityEvent::Updated
                    && entry.origin == Origin::Panel
                    && entry.changed(Order::shipping_country)
                    && entry
                        .actor
                        .as_ref()
                        .is_some_and(|actor| actor.id == staff.id)
            })
            .await;
        Ok(())
    }
    //#endregion resources/activity-log/9
}
