//! The test samples of docs/rust/deployment/workers.md.

mod schedule_halogenprune {
    //#region deployment/workers/6
    use laravel::schedule::{self, Schedule};

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule.command("halogen:prune").hourly();
        schedule.command("workflow:recover").every_five_minutes();
        schedule.command("workflow:prune").daily();
    }
    //#endregion deployment/workers/6
}
