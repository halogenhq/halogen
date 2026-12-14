//! The test samples of docs/rust/tutorial/set-up.md.

mod database_has_two_team_2 {
    use app::seeders::team;
    //#region tutorial/set-up/10
    use laravel::db::seeder;

    #[seeder(default, without_events)]
    pub async fn database() -> laravel::Result<()> {
        team().await?;

        Ok(())
    }
    //#endregion tutorial/set-up/10
}
