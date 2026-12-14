//! The test samples of docs/rust/forms/live-fields.md.

mod test_live_field {
    use app::admin::resources::CustomerResource;
    use app::docs::forms::live_fields::run_hook_field_changes::OrderResource;
    use app::models::DatabaseNotification;
    use app::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;

    /// The shop's panel with the page's orders, whose customer fills the shipping
    /// country.
    fn with_live_customer() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .resource::<OrderResource>()
            .resource::<CustomerResource>();
        app::testing::create_with(panel)
    }

    //#region forms/live-fields/5
    use app::models::{Customer, Order, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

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
    //#endregion forms/live-fields/5
}
