//! The test samples of docs/rust/widgets/charts.md.

mod testing {
    //#region widgets/charts/13
    use app::admin::widgets::RevenuePerWeek;
    use app::models::User;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_revenue_covers_sixteen_weeks(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let page = app
            .get("/admin")
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_halogen();
        let chart = page.widget_data::<RevenuePerWeek>().await;
        assert_eq!(chart.labels.len(), 16);
        Ok(())
    }
    //#endregion widgets/charts/13
}
