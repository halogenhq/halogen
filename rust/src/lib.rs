//! The Operations plugin of Halogen panels: what the application does outside its requests. It shows
//! how much waits on each queue, the jobs that failed for good, the batches, the runs of the
//! workflows and, with a schedule monitor, the scheduled tasks, under one group of the sidebar.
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
//! A job's payload and what a workflow takes and returns show nowhere, since they may hold a reset
//! link, a token or a customer's data. An error may quote them, so it shows on the page of its job or
//! its run alone.

mod batches;
mod failed_jobs;
mod placement;
mod policy;
mod queues;
mod schedule;
mod text;
mod workflows;

use halogen::cluster::ClusterInfo;
use halogen::i18n::Label;
use halogen::{Cluster, Panel, PanelId, Plugin};
use laravel::auth::Authenticatable;
use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::{Providers, ServiceProvider};
use laravel::hash::PasswordHash;
use serde::{Deserialize, Serialize};
pub use spatie_schedule_monitor;
use spatie_schedule_monitor::ScheduleMonitor;

pub use self::batches::{Batch, BatchResource, BatchState, Batches, CancelBatch};
pub use self::failed_jobs::{FailedJob, FailedJobResource, FailedJobs};
pub use self::placement::Placement;
pub use self::policy::{OperationsPolicy, OperationsUser};
pub use self::queues::{QueueSizesWidget, QueuesPage};
pub use self::schedule::{SchedulePage, ScheduledTask, ScheduledTasks, TaskHealth};
pub(crate) use self::text::OperationsText;
pub use self::workflows::{
    CancelRun, RetryRun, RunStatus, Step, StepStatus, WorkflowRun, WorkflowRunResource, WorkflowRuns,
};

/// The application's queued work in the panel, under the sidebar group Operations.
#[derive(Clone, Default)]
pub struct Operations {
    cluster: Option<ClusterInfo>,
    navigation_group: Option<Label>,
    queues: Vec<(String, String)>,
    schedule_monitor: Option<ScheduleMonitor>,
}

impl Operations {
    /// Files the pages in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.cluster = Some(ClusterInfo::of::<C>());
        self
    }

    /// Files the pages under the application's sidebar `group` in place of the plugin's.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.navigation_group = Some(group.into());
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

    /// Shows the tasks that `monitor` follows on a Schedule page, and brings its service provider.
    /// The application names the tasks on its own schedule with the same monitor, migrates its tables
    /// and runs `schedule-monitor:sync`.
    pub fn schedule_monitor(mut self, monitor: ScheduleMonitor) -> Self {
        self.schedule_monitor = Some(monitor);
        self
    }

    fn placement(&self) -> Placement {
        match self.cluster {
            Some(cluster) => Placement {
                cluster: Some(cluster),
                group: None,
            },
            None => Placement {
                cluster: None,
                group: Some(
                    self.navigation_group
                        .clone()
                        .unwrap_or_else(|| OperationsText::Operations.into()),
                ),
            },
        }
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
            providers.add(Spatie(spatie_schedule_monitor::service_provider(monitor.clone())));
        }
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        let place = |page: halogen::PageOptions<U>| match self.placement() {
            Placement {
                cluster: Some(cluster), ..
            } => page.cluster(cluster),
            Placement { group: Some(group), .. } => page.navigation_group(group),
            Placement { .. } => page,
        };
        let panel = panel
            .catalog::<OperationsText>()
            .page_with::<QueuesPage<U>>(place)
            .configured_resource(FailedJobResource::<U>::with_configuration(self.placement()))
            .configured_resource(BatchResource::<U>::with_configuration(self.placement()))
            .configured_resource(WorkflowRunResource::<U>::with_configuration(self.placement()));
        if self.schedule_monitor.is_some() {
            panel.page_with::<SchedulePage<U>>(place)
        } else {
            panel
        }
    }
}

struct OperationsServiceProvider;

impl ServiceProvider for OperationsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.instance(FailedJobs);
        app.instance(Batches);
        app.instance(WorkflowRuns);
    }
}

// Every Spatie package's provider is one type, `Package`, and Laravel registers a provider type once, until
// spatie/laravel-package-tools-rust#18.
struct Spatie<P>(P);

impl<P: ServiceProvider> ServiceProvider for Spatie<P> {
    fn providers(&self, providers: &mut Providers) {
        self.0.providers(providers);
    }

    fn config(&self, config: &mut Config, env: &Env) {
        self.0.config(config, env);
    }

    fn register(&self, app: &mut Registrar) {
        self.0.register(app);
    }

    fn boot(&self, app: &Container) -> impl Future<Output = laravel::Result<()>> + Send {
        self.0.boot(app)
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
