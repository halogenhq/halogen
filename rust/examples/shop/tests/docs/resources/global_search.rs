//! The test samples of docs/rust/resources/global-search.md.

mod test_inclusion_exclusion {
    //#region resources/global-search/13
    use app::docs::resources::global_search::choose_searchable_columns::CustomerResource;
    use app::docs::resources::global_search::match_related_values::OrderResource;
    use app::models::{Customer, Order, User};
    use app::policies::AdminPolicy;
    use halogen::testing::prelude::*;
    use halogen::{Panel, ResourcePage};
    use halogen_react::React;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    /// The shop's panel with the page's customers and orders, which the global search
    /// finds.
    /// Shop's `create_with` serves this panel in place of the shop's own. A test of the
    /// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
    fn with_global_search() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<CustomerResource>()
            .resource::<OrderResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_global_search)]
    async fn the_team_finds_an_order_by_its_customer(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let olivia = create!(Customer::factory() { name: "Olivia Martin" }).await?;
        let order = create!(Order::factory() { customer: &olivia }).await?;

        app.halogen::<User>()
            .global_search("olivia")
            .acting_as(&staff)
            .await
            .assert_global_search()
            .assert_global_search_result::<CustomerResource>(olivia.id)
            .assert_global_search_result_url::<OrderResource, _>(
                &order.number,
                ResourcePage::Edit(&order.number),
            );
        Ok(())
    }
    //#endregion resources/global-search/13
}
