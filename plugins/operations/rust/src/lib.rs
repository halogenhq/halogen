//! The Operations plugin of Halogen panels: what the application does outside its requests. It shows
//! how much waits on each queue, the jobs that failed for good, the batches, the runs of the
//! workflows and, with a schedule monitor, the scheduled tasks with their runs, under one group of the
//! sidebar.
//!
//! The application's user says who sees the work and who changes it, through [`OperationsUser`]:
//!
//! ```ignore
//! use halogen_operations::{Operations, OperationsUser};
//!
//! impl OperationsUser for User {
//!     fn can_view_operations(&self) -> bool {
//!         self.is_staff
//!     }
//!
//!     fn can_manage_operations(&self) -> bool {
//!         self.is_staff
//!     }
//! }
//!
//! Panel::new(AdminPolicy::view_panel).plugin::<Operations>()
//! ```
//!
//! [`Operations::finished_jobs`] keeps what ended, and [`OperationsUser::tasks`] names the work that the staff
//! starts from the panel.
//!
//! A job's payload and what a workflow takes and returns show nowhere, since they may hold a reset
//! link, a token or a customer's data. An error may quote them, so it shows on the page of its job or
//! its run alone.

mod batches;
mod failed_jobs;
mod finished_jobs;
mod policy;
mod queues;
mod runs;
mod schedule;
mod tasks;
mod workflows;

use std::time::Duration;

use halogen::i18n::Label;
use halogen::{AnyPanel, Cluster, Panel, PanelId, Placement, Plugin};
use laravel::auth::Authenticatable;
use laravel::container::Registrar;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::hash::PasswordHash;
use laravel::time::ExactDuration;
use serde::{Deserialize, Serialize};
pub use spatie_schedule_monitor;
use spatie_schedule_monitor::ScheduleMonitor;

pub use self::batches::{Batch, BatchResource, BatchState, Batches, CancelBatch};
pub use self::failed_jobs::{FailedJob, FailedJobResource, FailedJobs, RetryJob, RetryJobs};
pub use self::finished_jobs::FinishedJobResource;
pub use self::policy::{OperationsPolicy, OperationsUser};
pub use self::queues::{QueueSizesWidget, QueuesPage};
use self::runs::Recorder;
pub use self::runs::{FinishedJob, RunKind, RunOutcome};
pub use self::schedule::{ScheduledRun, ScheduledTask, ScheduledTaskResource, ScheduledTasks, TaskHealth};
pub use self::tasks::{Task, TaskList, TaskResource, TaskRun, Tasks};
pub use self::workflows::{
    CancelRun, RetryRun, RunStatus, Step, StepStatus, WorkflowRun, WorkflowRunResource, WorkflowRuns,
};

laravel::db::migrations!(fn migrations = "database/migrations");

/// The application's queued work in the panel, under the sidebar group Operations.
#[derive(Clone)]
pub struct Operations {
    placement: Placement,
    queues: Vec<(String, String)>,
    schedule_monitor: Option<ScheduleMonitor>,
    finished_jobs: bool,
    finished_jobs_retention: Duration,
    without_finished_jobs: Vec<String>,
}

impl Default for Operations {
    fn default() -> Self {
        Self {
            placement: Placement::default().navigation_group("Operations"),
            queues: Vec::new(),
            schedule_monitor: None,
            finished_jobs: false,
            finished_jobs_retention: runs::WEEK,
            without_finished_jobs: Vec::new(),
        }
    }
}

impl Operations {
    /// Files the pages in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.placement = self.placement.cluster::<C>();
        self
    }

    /// Files the pages under the application's sidebar `group` in place of the plugin's.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.placement = self.placement.navigation_group(group);
        self
    }

    /// Counts the jobs of `queues` too, each a connection and one of its queues, beside the default
    /// connection's own: `queues([("redis", "mail"), ("redis", "images")])`.
    pub fn queues<C: Into<String>, Q: Into<String>>(mut self, queues: impl IntoIterator<Item = (C, Q)>) -> Self {
        let queues = queues
            .into_iter()
            .map(|(connection, queue)| (connection.into(), queue.into()));
        self.queues.extend(queues);
        self
    }

    /// Keeps a row for each job that ends on a worker and each action that the panels queue, and lists them on a
    /// Finished jobs page: the name, how it ended, how long it took and who started it. A queue of many small jobs
    /// writes as many rows, which [`without_finished_jobs`](Self::without_finished_jobs) leaves out by name.
    pub fn finished_jobs(mut self) -> Self {
        self.finished_jobs = true;
        self
    }

    /// Keeps the finished jobs for `retention` in place of a week, as in `finished_jobs_retention(30.days())`.
    /// `halogen:prune` deletes the older ones. Where two panels set it, the shorter time holds.
    ///
    /// # Panics
    ///
    /// When `retention` is shorter than a second, so that the panel fails to build.
    #[track_caller]
    pub fn finished_jobs_retention(mut self, retention: impl Into<ExactDuration>) -> Self {
        let retention = *retention.into();
        assert!(
            retention.as_secs() >= 1,
            "the finished jobs' retention of {retention:?} is shorter than a second"
        );
        self.finished_jobs_retention = retention;
        self
    }

    /// Keeps no row for the jobs with these names, each as `#[job(name = "..")]` gives it.
    pub fn without_finished_jobs<N: Into<String>>(mut self, names: impl IntoIterator<Item = N>) -> Self {
        self.without_finished_jobs.extend(names.into_iter().map(Into::into));
        self
    }

    /// Shows the tasks that `monitor` follows on a Schedule page, and brings its service provider.
    /// The application names the tasks on its own schedule with the same monitor, migrates its tables
    /// and runs `schedule-monitor:sync`.
    pub fn schedule_monitor(mut self, monitor: ScheduleMonitor) -> Self {
        self.schedule_monitor = Some(monitor);
        self
    }
}

impl<U: OperationsUser, P: PanelId> Plugin<U, P> for Operations {
    const ID: &'static str = "operations";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(OperationsServiceProvider);
        if let Some(monitor) = &self.schedule_monitor {
            providers.add(spatie_schedule_monitor::service_provider(monitor.clone()));
        }
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        let place = |page: halogen::PageOptions<U>| page.placement(&self.placement);
        let panel = panel
            .page_with::<QueuesPage<U>>(place)
            .configured_resource(FailedJobResource::<U>::with_configuration(self.placement.clone()))
            .on_prune("finished jobs", runs::prune);
        let panel = if self.finished_jobs {
            panel.configured_resource(FinishedJobResource::<U>::with_configuration(self.placement.clone()))
        } else {
            panel
        };
        let panel = panel
            .configured_resource(BatchResource::<U>::with_configuration(self.placement.clone()))
            .configured_resource(WorkflowRunResource::<U>::with_configuration(self.placement.clone()));
        let panel = if U::tasks(Tasks::default()).is_empty() {
            panel
        } else {
            panel.configured_resource(TaskResource::<U>::with_configuration(self.placement.clone()))
        };
        if self.schedule_monitor.is_some() {
            panel.configured_resource(ScheduledTaskResource::<U>::with_configuration(self.placement.clone()))
        } else {
            panel
        }
    }

    async fn boot(&self, panel: &AnyPanel<U>, _config: &()) -> laravel::Result<()> {
        let tasks = U::tasks(Tasks::default());
        if let Some(task) = tasks.unqueued() {
            return Err(laravel::Error::msg(format!(
                "the task `{task}` runs in the request that starts it, and the Tasks page follows a queued one: add \
                 `queued()` or `queue(..)` to its definition"
            )));
        }
        let recorder = laravel::resolve::<Recorder>().await?;
        recorder.serves::<U>(panel.path());
        recorder.keep_tasks(&tasks);
        if self.finished_jobs {
            recorder.keep_jobs(self.finished_jobs_retention, &self.without_finished_jobs);
        }
        Ok(())
    }
}

struct OperationsServiceProvider;

impl ServiceProvider for OperationsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.instance(FailedJobs);
        app.instance(Batches);
        app.instance(WorkflowRuns);
        app.instance(ScheduledTasks);
        app.instance(TaskList);
        app.instance(Recorder::default());
        app.migrations().add(migrations());
        app.translations(laravel::embed!("lang"));
        let events = app.events();
        events.listen(runs::on_job);
        events.listen(runs::on_started);
        events.listen(runs::on_ended);
    }
}

/// The user whom the plugin directory's check signs in, who may do everything.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CheckUser {
    pub id: i64,
}

impl Authenticatable for CheckUser {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl OperationsUser for CheckUser {
    fn can_view_operations(&self) -> bool {
        true
    }

    fn can_manage_operations(&self) -> bool {
        true
    }
}
