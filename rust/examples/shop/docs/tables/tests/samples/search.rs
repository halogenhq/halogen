//! The test samples of docs/rust/tables/search.md.

mod test_search {
    //#region tables/search/14
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn staff_find_an_order_by_its_number(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let wanted = create!(Order::factory() { number: "40263" }).await?;
        let other = create!(Order::factory() { number: "40481" }).await?;

        app.halogen()
            .search("40263")
            .index::<OrderResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .resource::<OrderResource>()
            .assert_can_see_table_records([&wanted.number])
            .assert_can_not_see_table_records([&other.number]);
        Ok(())
    }
    //#endregion tables/search/14
}
