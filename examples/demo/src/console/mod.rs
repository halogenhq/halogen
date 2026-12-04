mod make_halogen_user;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // The covers that writers dropped and never saved, and the subscribers' workbooks, which hold
    // readers' addresses, leave the disk once they are stale.
    schedule.command("halogen:prune").hourly();
}
