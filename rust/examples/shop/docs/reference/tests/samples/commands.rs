//! The test samples of docs/rust/reference/commands.md.

mod halogendoctor {
    //#region reference/commands/17
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_shop_passes_the_doctor(app: Application) {
        app.command("halogen:doctor --strict")
            .await
            .assert_successful();
    }
    //#endregion reference/commands/17
}

mod halogenprune {
    //#region reference/commands/19
    use laravel::schedule::{self, Schedule};

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule.command("halogen:prune").hourly();
    }
    //#endregion reference/commands/19
}
