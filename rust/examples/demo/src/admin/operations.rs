//! The magazine's side of the Operations plugin (`halogen-operations`): the
//! queue that sends the issues and the exports, the jobs that failed or finished, the schedule's tasks and the
//! one that the editors start.

use halogen::{Action, ActionDefinition, ActionResult, Icon};
use halogen_operations::spatie_schedule_monitor::{MonitoredTask, ScheduleMonitor};
use halogen_operations::{Operations, OperationsUser, Task, Tasks};
use laravel::auth::Access;
use laravel::lang;
use laravel::time::ToSpan;

use crate::admin::navigation::OperationsCluster;
use crate::jobs;
use crate::models::{Post, Publication, User};
use crate::policies::AdminPolicy;

/// The editors, who send the issues, watch them go out, and the admins retry or forget what failed.
impl OperationsUser for User {
    fn can_view_operations(&self) -> bool {
        self.role.can_edit()
    }

    fn can_manage_operations(&self) -> bool {
        self.is_admin()
    }

    fn tasks(tasks: Tasks<Self>) -> Tasks<Self> {
        tasks.add::<RebuildSearchIndex>()
    }

    async fn find_for_operations(id: i64) -> laravel::Result<Option<Self>> {
        Self::find(id).await
    }
}

/// Puts every post of the title into the website's search index again, as each save does for its own post, such as
/// after the search engine's settings change. A title's archive takes longer than a request, so it runs on the
/// search queue's own worker, one rebuild at a time, for up to half an hour.
#[derive(Action)]
pub struct RebuildSearchIndex;

impl Action for RebuildSearchIndex {
    type Model = Task;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Task, ()>) -> ActionDefinition<Task, ()> {
        definition
            .label("Rebuild the search index")
            .past_label("Rebuilt the search index")
            .icon(Icon::ScanSearch)
            .requires_confirmation()
            .modal_description("Runs in the background")
            .queue("search")
            .timeout(30.minutes())
            .without_overlapping()
    }

    async fn authorize(user: &User, _task: &Task) -> laravel::Result<Access> {
        Ok(AdminPolicy::update_settings(user).into())
    }

    async fn handle(_task: &mut Task, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let posts = Post::query()
            .filter(Post::publication_id.eq(halogen::tenancy::key::<Publication>()?))
            .pluck(Post::id)
            .await?;
        for post in &posts {
            jobs::reindex(*post).await?;
        }
        Ok(ActionResult::success(lang::choice!(
            posts.len(),
            "The search index holds the title's one post",
            "The search index holds the title's :count posts"
        )))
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
        task("webhook-client:prune", "0 0 * * *"),
    ])
    .expect("each task has a name of its own")
}

/// Its pages are the Operations cluster's, one item of the Administration desk.
pub fn operations() -> Operations {
    Operations::default()
        .cluster::<OperationsCluster>()
        .finished_jobs()
        .schedule_monitor(monitor())
}
