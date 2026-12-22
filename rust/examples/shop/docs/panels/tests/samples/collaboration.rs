//! The samples of docs/panels/collaboration.md.

mod test_sample {
    //#region panels/collaboration/discussions-7
    use app::models::{Order, User};
    use halogen::testing::MessageInput;
    use halogen::testing::prelude::*;
    use laravel::notification;
    use laravel::testing::prelude::*;
    use panels::collaboration::give_resources_records_discussion::OrderResource;
    use panels::collaboration::turn_discussions;

    /// The page's panel with its discussions, over the page's orders.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_discussions() -> Application {
        app::testing::create_with(turn_discussions::panel().resource::<OrderResource>())
    }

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
        let link = format!("/admin/orders/{}", order.number);
        notifications.assert_discussion_notified_where(&admin, |notification| {
            notification.actions.iter().any(|action| {
                action.url.as_deref().is_some_and(|url| url.contains(&link))
            })
        });
        Ok(())
    }
    //#endregion panels/collaboration/discussions-7
}
