//! The test samples of docs/rust/realtime/discussions.md.

mod test_sample {
    use app::docs::realtime::discussions::give_resources_records_discussion::OrderResource;
    use app::docs::realtime::discussions::turn_discussions;

    /// The page's panel with its discussions, over the page's orders.
    fn with_discussions() -> Application {
        app::testing::create_with(turn_discussions::panel().resource::<OrderResource>())
    }
    //#region realtime/discussions/7
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::notification;
    use laravel::testing::prelude::*;

    #[laravel::test(app = with_discussions)]
    async fn a_mention_notifies_the_admin(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;
        let notifications = notification::fake();

        app.halogen()
            .post_message::<OrderResource>(
                &order.number,
                MessageInput::new("@Olivia, refund or reship?").mention(&admin),
            )
            .acting_as(&staff)
            .await
            .assert_created();
        notifications.assert_discussion_notified(&admin);
        Ok(())
    }
    //#endregion realtime/discussions/7
}
