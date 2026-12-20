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

mod averages {
    use app::models::{Customer, Order};
    use halogen::widgets::{Interval, Partition, Stat, Trend};
    use laravel::model::create;
    use laravel::numeric::Decimal;
    use laravel::testing::prelude::*;
    use laravel::time::{Timestamp, civil};

    #[laravel::test]
    async fn an_average_rounds_a_tie_away_from_zero_at_the_totals_scale(
        _app: Application,
    ) -> laravel::Result<()> {
        let customer = Customer::factory().create().await?;
        let placed_at: Timestamp = "2026-04-10T12:00:00Z".parse()?;
        for amount in ["10.00", "10.25"] {
            let total: Decimal = amount.parse()?;
            create!(Order::factory() { customer: &customer, total: total, placed_at: placed_at }).await?;
        }

        let orders = || Order::query().filter(Order::customer_id.eq(customer.id));
        let stat = Stat::of(orders()).avg(Order::total).await?;
        assert_eq!(json!(stat)["value"], "10.13");

        let day = civil::date(2026, 4, 10);
        let days = Trend::of(orders(), Order::placed_at)
            .per(Interval::Day)
            .between(day, day)
            .avg(Order::total)
            .await?;
        assert_eq!(days.len(), 1);
        assert_eq!(days[0].aggregate, 10.13);

        let groups = Partition::of(orders(), Order::customer_id)
            .labels(Customer::name)
            .avg(Order::total)
            .await?;
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].aggregate, 10.13);
        Ok(())
    }
}
