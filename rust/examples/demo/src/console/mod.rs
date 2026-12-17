mod make_halogen_user;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // The covers that writers dropped and never saved, and the subscribers' workbooks, which hold
    // readers' addresses, leave the disk once they are stale, and the activity log keeps a year.
    schedule.command("halogen:prune").hourly();
    // What the admins' Health page shows, and who hears of a check that fails.
    schedule.command("health:check").every_minute();
}
