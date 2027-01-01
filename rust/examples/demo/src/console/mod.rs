mod make_halogen_user;

use laravel::schedule::{self, Schedule};

use crate::admin::operations;

// The Operations plugin's Schedule page follows each task, under the name that its monitor registers it with.
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    let monitor = operations::monitor();
    let mut monitored = |name: &str, command: &str| {
        monitor
            .register(name, schedule.command(command))
            .expect("a task of the monitor");
    };
    // The covers that writers dropped and never saved, and the subscribers' workbooks, which hold
    // readers' addresses, leave the disk once they are stale, and the activity log keeps a year.
    monitored("halogen:prune", "halogen:prune");
    // What the admins' Health page shows, and who hears of a check that fails.
    monitored("health:check", "health:check");
    // The night's backup, after the old archives go, never beside one that an admin started, and the
    // morning's check of the destination.
    monitored("backup:clean", "backup:clean --isolated");
    monitored("backup:run", "backup:run --isolated");
    monitored("backup:monitor", "backup:monitor");
    // The monitor keeps a month of the tasks' runs.
    monitored("schedule-monitor:prune", "schedule-monitor:prune");
    // The calls of the newsletter's provider, which name its readers, go after a month.
    monitored("webhook-client:prune", "webhook-client:prune");
}
