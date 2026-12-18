//! The magazine's side of the Operations plugin (`halogen-operations`, from a repository of its own): the
//! queue that sends the issues and the exports, the jobs that failed, and the schedule's tasks.

use halogen_operations::spatie_schedule_monitor::{MonitoredTask, ScheduleMonitor};
use halogen_operations::{Operations, OperationsUser};

use crate::admin::navigation::OperationsCluster;
use crate::models::User;

/// The editors, who send the issues, watch them go out, and the admins retry or forget what failed.
impl OperationsUser for User {
    fn can_view_operations(&self) -> bool {
        self.role.can_edit()
    }

    fn can_manage_operations(&self) -> bool {
        self.is_admin()
    }
}

/// The schedule's tasks, by the names that `console::schedule` registers them with, which the Schedule
/// page follows.
pub fn monitor() -> ScheduleMonitor {
    let task = |name: &str, cron: &str| MonitoredTask::new(name, cron).expect("a five-field cron expression");
    ScheduleMonitor::new([
        task("halogen:prune", "0 * * * *"),
        task("health:check", "* * * * *"),
        task("backup:clean", "0 1 * * *"),
        task("backup:run", "30 1 * * *"),
        task("backup:monitor", "0 9 * * *"),
        task("schedule-monitor:prune", "0 2 * * *"),
    ])
    .expect("each task has a name of its own")
}

/// Its pages are the Operations cluster's, one item of the Administration desk.
pub fn operations() -> Operations {
    Operations::default()
        .cluster::<OperationsCluster>()
        .schedule_monitor(monitor())
}
