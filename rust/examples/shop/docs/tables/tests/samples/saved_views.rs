//! The test samples of docs/tables/tabs-and-saved-views.md.

mod test_tab {
    //#region tables/saved-views/tabs-5
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_pending_tab_holds_pending_orders(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let pending = create!(Order::factory() { status: OrderStatus::Pending }).await?;
        let shipped = create!(Order::factory() { status: OrderStatus::Shipped }).await?;

        for (order, count) in [(&pending, 1), (&shipped, 0)] {
            app.halogen()
                .query([("tab", "pending")])
                .search(&order.number)
                .index::<OrderResource>()
                .acting_as(&staff)
                .await
                .assert_halogen()
                .assert_count_table_records(count);
        }
        Ok(())
    }
    //#endregion tables/saved-views/tabs-5
}

mod test_view {
    use app::models::User;
    use app::policies::AdminPolicy;
    use halogen::Panel;
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::db;
    use laravel::testing::prelude::*;
    use tables::saved_views::store_views::SavedView;
    use tables::saved_views::tabs::add_tabs::OrderResource;

    // Shop's own panel keeps no views.
    fn with_views() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .saved_views::<SavedView>()
            .resource::<OrderResource>();
        app::testing::create_with(panel)
    }

    async fn create_saved_views() -> laravel::Result<()> {
        db::default_connection()?
            .schema()
            .create("saved_views", |table| {
                table.ulid("id").primary();
                table.foreign_id("user_id");
                table.string("panel");
                table.string("resource");
                table.string("name");
                table.json("state");
                table.boolean("shared").default(false);
                table.boolean("is_default").default(false);
                table.timestamps();
            })
            .await
    }

    #[laravel::test(app = with_views)]
    async fn the_list_opens_with_the_default_view(
        app: Application,
    ) -> laravel::Result<()> {
        create_saved_views().await?;
        //#region tables/saved-views/views-test
        use halogen::testing::SavedViewChoice;

        let staff = User::factory().staff().create().await?;

        app.halogen()
            .query([("tab", "pending")])
            .save_view::<OrderResource>(SavedViewChoice::new("To pack").as_default())
            .acting_as(&staff)
            .await
            .assert_redirect_back();

        app.halogen()
            .index::<OrderResource>()
            .acting_as(&staff)
            .await
            .assert_redirect_to("/admin/orders?tab=pending");
        //#endregion tables/saved-views/views-test
        Ok(())
    }
}
