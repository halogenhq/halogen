//! The test samples of docs/rust/widgets/stats.md.

mod testing {
    //#region widgets/stats/16
    use app::admin::widgets::ShopOverview;
    use app::models::User;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_overview_opens_on_the_revenue(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let page = app
            .get("/admin")
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_halogen();
        let overview = page.widget_data::<ShopOverview>().await;
        assert_eq!(overview.stats[0].label, "Revenue");
        Ok(())
    }
    //#endregion widgets/stats/16
}
