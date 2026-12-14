//! The test samples of docs/rust/forms/markdown-editor.md.

mod testing {
    //#region forms/markdown-editor/8
    use app::admin::resources::CustomerResource;
    use app::models::{DatabaseNotification, Order, User};
    use app::policies::AdminPolicy;
    use forms_rich_fields::markdown_editor::usage::OrderResource;
    use halogen::Panel;
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::testing::prelude::*;

    /// The shop's panel with the page's orders, whose notes are Markdown.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_markdown_notes() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .resource::<OrderResource>()
            .resource::<CustomerResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_markdown_notes)]
    async fn notes_stay_short(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;
        let long = FormData::new()
            .set(Order::number, &order.number)
            .set(Order::customer_id, order.customer_id)
            .set(Order::total, order.total.clone())
            .set(Order::shipping_country, &order.shipping_country)
            .set(Order::placed_at, order.placed_at)
            .set(Order::notes, Some("x".repeat(5_001)));

        app.halogen()
            .update::<OrderResource>(&order.number, long)
            .acting_as(&staff)
            .await
            .assert_unprocessable()
            .assert_invalid(&["notes"]);
        Ok(())
    }
    //#endregion forms/markdown-editor/8
}
