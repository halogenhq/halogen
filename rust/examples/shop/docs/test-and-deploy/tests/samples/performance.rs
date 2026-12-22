//! Samples for docs/production/performance.md.

mod show_list_records_2 {
    //#region test-and-deploy/performance/large-tables-8
    use app::models::{Customer, User};
    use app::policies::AdminPolicy;
    use halogen::Panel;
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::testing::prelude::*;
    use test_and_deploy::performance::show_list_records::CustomerResource;

    /// The shop's panel with the page's customers.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_lazy_customers() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<CustomerResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_lazy_customers)]
    async fn the_customers_arrive_after_the_list(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let customer = Customer::factory().create().await?;

        app.halogen()
            .search(&customer.email)
            .index::<CustomerResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .missing("records")
            .load_table()
            .await
            .assert_can_see_table_records([customer.id]);
        Ok(())
    }
    //#endregion test-and-deploy/performance/large-tables-8
}
