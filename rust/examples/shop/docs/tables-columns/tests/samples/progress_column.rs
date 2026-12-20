//! The test samples of docs/rust/tables/progress-column.md.

mod testing {
    //#region tables/progress-column/10
    use app::models::{Product, User};
    use app::policies::AdminPolicy;
    use halogen::Panel;
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::model::create;
    use laravel::numeric::Decimal;
    use laravel::testing::prelude::*;
    use tables_columns::progress_column::max::ProductResource;

    /// The shop's panel with the page's products, whose cost fills a bar toward the
    /// price. A test of the app's own panel leaves out `app = ..`.
    fn with_cost_column() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ProductResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_cost_column)]
    async fn the_price_fills_the_bar_of_the_cost(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = create!(Product::factory() {
            price: "159.95".parse::<Decimal>()?,
            cost: Some("119.95".parse::<Decimal>()?),
        })
        .await?;

        app.halogen()
            .search(&product.name)
            .index::<ProductResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .equals("records.data.0.cost", "119.95")
            .equals("records.data.0.$maxValues.cost", "159.95");
        Ok(())
    }
    //#endregion tables/progress-column/10
}
