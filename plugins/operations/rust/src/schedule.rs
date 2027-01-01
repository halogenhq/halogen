use halogen::action::{Actions, ViewAction};
use halogen::entries::{Infolist, RepeatableEntry, TableColumn, TextEntry};
use halogen::store::{Capability, RecordStore};
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Badge, Color, HasColor, HasOptions, Icon};
use laravel::db::Json;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use spatie_schedule_monitor::{Health, LogItem, MonitoredTask, ScheduleMonitor, TaskState, TaskStatus};

use crate::runs::{RunOutcome, took};
use crate::{OperationsPolicy, OperationsUser};

const SHOWN_RUNS: usize = 25;

/// How a scheduled task does.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, halogen::HasLabel, HasColor,
)]
#[serde(rename_all = "snake_case")]
pub enum TaskHealth {
    #[label("Healthy")]
    #[color(Success)]
    Healthy,
    #[label("Running")]
    #[color(Info)]
    Running,
    #[label("Failed")]
    #[color(Danger)]
    Failed,
    #[label("Late")]
    #[color(Danger)]
    Late,
    /// The monitor's table doesn't hold every task until `schedule-monitor:sync` runs.
    #[label("Not synced")]
    #[color(Warning)]
    NotSynced,
}

impl From<Health> for TaskHealth {
    fn from(health: Health) -> Self {
        match health {
            Health::Healthy => Self::Healthy,
            Health::Running => Self::Running,
            Health::Failed => Self::Failed,
            Health::Late => Self::Late,
        }
    }
}

/// A run of a scheduled task, without its output, which may hold a secret.
#[derive(Clone, Serialize, Deserialize, halogen::Input)]
pub struct ScheduledRun {
    pub outcome: RunOutcome,
    pub started_at: Timestamp,
    pub took: Option<String>,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}

/// A task that the application's schedule monitor follows.
#[derive(halogen::Row, Serialize, Clone)]
pub struct ScheduledTask {
    #[row(key)]
    pub name: String,
    pub expression: String,
    pub health: TaskHealth,
    pub last_finished_at: Option<Timestamp>,
    pub next_due_at: Option<Timestamp>,
    /// The newest runs, on the task's own page alone.
    pub runs: Json<Vec<ScheduledRun>>,
}

async fn tasks() -> laravel::Result<Vec<ScheduledTask>> {
    let monitor = laravel::resolve::<ScheduleMonitor>().await?;
    let states = monitor.tasks().await?;
    let now = laravel::now().timestamp();
    let is_synced = |task: &MonitoredTask| states.iter().any(|state| state.name == task.name());
    // One read for all, which fails while a task isn't synced.
    let statuses = if monitor.definitions().all(is_synced) {
        monitor.statuses(now).await?
    } else {
        let mut statuses = Vec::new();
        for task in monitor.definitions().filter(|task| is_synced(task)) {
            statuses.extend(monitor.status(task.name(), now).await?);
        }
        statuses
    };
    monitor
        .definitions()
        .map(|task| {
            let name = task.name();
            scheduled(
                task,
                states.iter().find(|state| state.name == name),
                statuses.iter().find(|status| status.name == name),
            )
        })
        .collect()
}

fn scheduled(
    task: &MonitoredTask,
    state: Option<&TaskState>,
    status: Option<&TaskStatus>,
) -> laravel::Result<ScheduledTask> {
    Ok(ScheduledTask {
        name: task.name().to_owned(),
        expression: task.expression().to_owned(),
        health: status.map_or(TaskHealth::NotSynced, |status| status.health.into()),
        last_finished_at: state
            .and_then(|state| state.last_finished_at)
            .map(Timestamp::from_millisecond)
            .transpose()?,
        next_due_at: status
            .map(|status| Timestamp::from_millisecond(status.next_due_at))
            .transpose()?,
        runs: Json(Vec::new()),
    })
}

// The monitor logs a run's start and its end, and the end knows how long the run took.
async fn newest_runs(task: &str) -> laravel::Result<Vec<ScheduledRun>> {
    let logs = laravel::resolve::<ScheduleMonitor>().await?.logs(task).await?;
    logs.into_iter()
        .rev()
        .filter_map(|log| Some((ended(&log)?, log)))
        .take(SHOWN_RUNS)
        .map(|(outcome, log)| {
            Ok(ScheduledRun {
                outcome,
                started_at: Timestamp::from_millisecond(log.created_at - log.runtime_ms.unwrap_or(0))?,
                took: log.runtime_ms.map(took),
                exit_code: log.exit_code,
                error: log.failure_message,
            })
        })
        .collect()
}

fn ended(log: &LogItem) -> Option<RunOutcome> {
    match log.kind.as_str() {
        "finished" => Some(RunOutcome::Succeeded),
        "failed" => Some(RunOutcome::Failed),
        "skipped" => Some(RunOutcome::Skipped),
        _ => None,
    }
}

/// The tasks of the application's schedule, under the plugin's `schedule_monitor`.
#[halogen::resource(
    store = ScheduledTasks,
    policy = OperationsPolicy,
    configuration = halogen::Placement,
    slug = "schedule",
    model_label = "scheduled task",
    plural_model_label = "scheduled tasks",
    navigation_label = "Schedule",
    record_title_attribute = ScheduledTask::name,
    navigation_icon = Icon::CalendarClock,
    navigation_sort = 5,
    without_create_page,
    without_edit_page
)]
impl<U: OperationsUser> halogen::StoreHooks for ScheduledTaskResource<U> {
    fn table(table: Table<ScheduledTask>) -> Table<ScheduledTask> {
        table
            .columns((
                TextColumn::new(ScheduledTask::name).label("Task"),
                TextColumn::new(ScheduledTask::health)
                    .label("Health")
                    .badge()
                    .labels(TaskHealth::options())
                    .colors(TaskHealth::colors()),
                TextColumn::new(ScheduledTask::expression).label("Runs"),
                TextColumn::new(ScheduledTask::last_finished_at)
                    .label("Last finished")
                    .since()
                    .date_time_tooltip()
                    .placeholder("Never"),
                TextColumn::new(ScheduledTask::next_due_at)
                    .label("Next due")
                    .date_time()
                    .placeholder("Run schedule-monitor:sync"),
            ))
            .empty_state_heading("No tasks")
            .empty_state_description("The schedule monitor follows none.")
            .empty_state_icon(Icon::CalendarClock)
            .paginated([25, 50, 100])
    }

    fn infolist(infolist: Infolist<ScheduledTask>) -> Infolist<ScheduledTask> {
        infolist.components((
            TextEntry::new(ScheduledTask::name).label("Task"),
            TextEntry::new(ScheduledTask::health)
                .label("Health")
                .badge()
                .labels(TaskHealth::options())
                .colors(TaskHealth::colors()),
            TextEntry::new(ScheduledTask::expression).label("Runs"),
            TextEntry::new(ScheduledTask::next_due_at)
                .label("Next due")
                .date_time()
                .placeholder("Run schedule-monitor:sync"),
            RepeatableEntry::new(ScheduledTask::runs)
                .label("Newest runs")
                .column_span_full()
                .schema((
                    TextEntry::new(ScheduledRun::started_at).date_time(),
                    TextEntry::new(ScheduledRun::outcome)
                        .badge()
                        .labels(RunOutcome::options())
                        .colors(RunOutcome::colors()),
                    TextEntry::new(ScheduledRun::took).placeholder("Unknown"),
                    TextEntry::new(ScheduledRun::exit_code).placeholder("None"),
                    TextEntry::new(ScheduledRun::error).placeholder("None"),
                ))
                .table([
                    TableColumn::new("Started"),
                    TableColumn::new("Outcome"),
                    TableColumn::new("Took"),
                    TableColumn::new("Exit code"),
                    TableColumn::new("Error"),
                ]),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>()
    }

    // What needs someone: a task that failed or is late, and one that isn't synced, whose failures don't show.
    async fn navigation_badge(_user: &U) -> laravel::Result<Option<Badge>> {
        let tasks = tasks().await?;
        let count = |healths: &[TaskHealth]| tasks.iter().filter(|task| healths.contains(&task.health)).count();
        let (failing, not_synced) = (
            count(&[TaskHealth::Failed, TaskHealth::Late]),
            count(&[TaskHealth::NotSynced]),
        );
        Ok(match (failing, not_synced) {
            (0, 0) => None,
            (0, _) => Some(Badge::new(not_synced).color(Color::Warning)),
            _ => Some(Badge::new(failing + not_synced).color(Color::Danger)),
        })
    }
}

/// The monitored tasks by name.
pub struct ScheduledTasks;

impl<U: OperationsUser> TableSource<U> for ScheduledTasks {
    type Row = ScheduledTask;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<ScheduledTask>> {
        let mut tasks = tasks().await?;
        tasks.sort_by(|a, b| a.name.cmp(&b.name));
        if matches!(query.sort.first(), Some((_, SortDirection::Desc))) {
            tasks.reverse();
        }
        let total = tasks.len() as u64;
        Ok(SourcePage::new(
            tasks
                .into_iter()
                .skip(usize::try_from(query.offset())?)
                .take(usize::try_from(query.per_page)?)
                .collect(),
        )
        .total(total))
    }
}

impl<U: OperationsUser> RecordStore<U> for ScheduledTasks {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Exists];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<ScheduledTask>> {
        let Some(mut task) = tasks().await?.into_iter().find(|task| task.name == key) else {
            return Ok(None);
        };
        if task.health != TaskHealth::NotSynced {
            task.runs = Json(newest_runs(key).await?);
        }
        Ok(Some(task))
    }

    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        let monitor = laravel::resolve::<ScheduleMonitor>().await?;
        Ok(monitor.definitions().any(|task| task.name() == key))
    }
}
