//! Samples for docs/test-and-deploy/test-resources.md.

mod open_dashboard_read_widgets {
    //#region test-and-deploy/test-resources/pages-and-widgets-1
    use app::admin::dashboard::ShopDashboard;
    use app::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_dashboard_counts_the_months_orders_by_status(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let before = app
            .halogen()
            .page::<ShopDashboard>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .widget_data::<OrdersByStatus>()
            .await;
        Order::factory().count(2).create().await?;
        create!(Order::factory() { status: OrderStatus::Cancelled }).await?;

        let home = app
            .halogen()
            .page::<ShopDashboard>()
            .acting_as(&staff)
            .await
            .assert_halogen();
        home.component("Halogen/Dashboard")
            .equals("dashboard.url", "/admin")
            .assert_widget_visible::<ShopOverview>()
            .assert_widget_visible::<RevenuePerWeek>();

        let overview = home.widget_data::<ShopOverview>().await;
        assert_eq!(overview.stats[0].label, "Revenue");

        let statuses = home.widget_data::<OrdersByStatus>().await;
        assert_eq!(statuses.labels[0], "Pending");
        // The seed's orders count too, so the test compares the counts with the ones
        // before.
        let added: Vec<f64> = statuses.datasets[0]
            .data
            .iter()
            .zip(&before.datasets[0].data)
            .map(|(after, before)| after - before)
            .collect();
        assert_eq!(added, [2.0, 0.0, 0.0, 0.0, 1.0]);
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/pages-and-widgets-1
}

mod open_save_schema_page {
    //#region test-and-deploy/test-resources/pages-and-widgets-2
    use app::admin::pages::{Profile, ProfilePage};
    use app::models::User;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn an_empty_name_goes_back_to_its_field(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let panel = app.halogen();

        let refused = panel
            .submit::<ProfilePage>(
                FormData::new()
                    .set(Profile::name, "")
                    .set(Profile::email, staff.email.as_str()),
            )
            .submitted_from(&panel.page_url::<ProfilePage>())
            .acting_as(&staff)
            .await;
        refused.assert_redirect_back_with_errors(&["name"]);

        panel
            .page::<ProfilePage>()
            .acting_as(&staff)
            .with_cookies_from(&refused)
            .await
            .assert_halogen()
            .schema_page::<ProfilePage>()
            .assert_has_form_errors([Profile::name])
            .assert_not_notified();
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/pages-and-widgets-2
}
