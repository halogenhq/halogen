//! The test samples of docs/rust/infolists/entry-basics.md.

mod testing {
    //#region infolists/entry-basics/22
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::numeric::Decimal;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn only_an_admin_receives_a_products_cost(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let staff = User::factory().staff().create().await?;
        let product = create!(Product::factory() {
            name: "Aria Wireless Headphones",
            cost: Some("118.50".parse::<Decimal>()?),
        })
        .await?;

        app.halogen()
            .show::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>()
            .assert_infolist_entry_state(Product::name, "Aria Wireless Headphones")
            .assert_infolist_entry_state(Product::cost, "118.50");

        app.halogen()
            .show::<ProductResource>(&product.slug)
            .acting_as(&staff)
            .await
            .assert_halogen()
            .resource::<ProductResource>()
            .assert_infolist_entry_exists(Product::price)
            .assert_infolist_entry_hidden(Product::cost)
            .missing("record.cost");
        Ok(())
    }
    //#endregion infolists/entry-basics/22
}
