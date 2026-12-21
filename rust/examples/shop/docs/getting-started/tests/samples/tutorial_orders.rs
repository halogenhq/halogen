//! The samples of docs/getting-started/tutorial-orders.md.

mod seeded_sales_populate_workflow {
    use app::seeders::{catalog, sales, team};
    //#region getting-started/tutorial-orders/6
    use laravel::db::seeder;
    use laravel::time::{Timestamp, ToSpan};

    #[seeder(default, without_events)]
    pub async fn database() -> laravel::Result<()> {
        team().await?;
        catalog().await?;
        sales().await?;

        Ok(())
    }

    /// The moment that many minutes before the seed runs.
    fn ago(minutes: i64) -> Timestamp {
        (laravel::now() - minutes.minutes()).into()
    }
    //#endregion getting-started/tutorial-orders/6
}
