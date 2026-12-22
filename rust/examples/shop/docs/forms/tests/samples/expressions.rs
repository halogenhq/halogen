//! The test samples of docs/forms/conditional-fields.md.

mod test_live_field {
    //#region forms/expressions/live-fields-5
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, DatabaseNotification, Order, User};
    use app::policies::AdminPolicy;
    use forms::expressions::live_fields::run_hook_field_changes::OrderResource;
    use halogen::Panel;
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::testing::prelude::*;

    /// The shop's panel with the page's orders, whose customer fills the shipping
    /// country.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_live_customer() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .resource::<OrderResource>()
            .resource::<CustomerResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_live_customer)]
    async fn the_customer_fills_the_country(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let customer = Customer::factory().create().await?;

        app.halogen()
            .form_state::<OrderResource>(FormData::new().set(Order::number, "10264"))
            .set(Order::customer_id, customer.id)
            .acting_as(&staff)
            .await
            .assert_set(Order::shipping_country, customer.country.clone());
        Ok(())
    }
    //#endregion forms/expressions/live-fields-5
}
