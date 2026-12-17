use halogen::form::Form;
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Badge, Color, HasColor, HasOptions, Icon, PageTable};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use spatie_schedule_monitor::{Health, MonitoredTask, ScheduleMonitor, TaskState, TaskStatus};

use crate::{OperationsPolicy, OperationsText, OperationsUser};

/// How a scheduled task does.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, halogen::HasLabel, HasColor,
)]
#[serde(rename_all = "snake_case")]
pub enum TaskHealth {
    #[label(OperationsText::ScheduleHealthy)]
    #[color(Success)]
    Healthy,
    #[label(OperationsText::ScheduleRunning)]
    #[color(Info)]
    Running,
    #[label(OperationsText::ScheduleFailed)]
    #[color(Danger)]
    Failed,
    #[label(OperationsText::ScheduleLate)]
    #[color(Danger)]
    Late,
    /// The monitor's table doesn't hold every task until `schedule-monitor:sync` runs.
    #[label(OperationsText::ScheduleNotSynced)]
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

/// A task that the application's schedule monitor follows.
#[derive(halogen::Row, Serialize, Clone)]
pub struct ScheduledTask {
    #[row(key)]
    pub name: String,
    pub expression: String,
    pub health: TaskHealth,
    pub last_finished_at: Option<Timestamp>,
    pub next_due_at: Option<Timestamp>,
}

// The monitor answers for no task while one isn't synced (spatie/laravel-schedule-monitor-rust#18), so until the sync
// every task is "Not synced".
async fn tasks() -> laravel::Result<Vec<ScheduledTask>> {
    let monitor = laravel::resolve::<ScheduleMonitor>().await?;
    let states = monitor.tasks().await?;
    let is_synced = monitor
        .definitions()
        .all(|task| states.iter().any(|state| state.name == task.name()));
    let statuses = if is_synced {
        monitor.statuses(laravel::now().timestamp()).await?
    } else {
        Vec::new()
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
    })
}

/// The tasks of the application's schedule, under the plugin's `schedule_monitor`.
#[halogen::page(
    slug = "schedule",
    title = OperationsText::ScheduleTitle,
    policy = OperationsPolicy::view_any,
    navigation_icon = Icon::CalendarClock,
    navigation_sort = 5
)]
impl<U: OperationsUser> halogen::Page for SchedulePage<U> {
    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<U>> {
        let table = Table::new()
            .columns((
                TextColumn::new(ScheduledTask::name).label(OperationsText::ScheduleTask),
                TextColumn::new(ScheduledTask::health)
                    .label(OperationsText::ScheduleHealth)
                    .badge()
                    .labels(TaskHealth::options())
                    .colors(TaskHealth::colors()),
                TextColumn::new(ScheduledTask::expression).label(OperationsText::ScheduleRuns),
                TextColumn::new(ScheduledTask::last_finished_at)
                    .label(OperationsText::ScheduleLastFinished)
                    .since()
                    .date_time_tooltip()
                    .placeholder(OperationsText::ScheduleNever),
                TextColumn::new(ScheduledTask::next_due_at)
                    .label(OperationsText::ScheduleNextDue)
                    .date_time()
                    .placeholder(OperationsText::ScheduleSync),
            ))
            .empty_state_heading(OperationsText::ScheduleEmptyHeading)
            .empty_state_description(OperationsText::ScheduleEmptyDescription)
            .empty_state_icon(Icon::CalendarClock)
            .paginated([25, 50, 100]);
        Some(PageTable::source(ScheduledTasks, table))
    }

    // What needs someone: a task that failed or is late, and one that isn't synced, whose failures don't show.
    fn navigation_badge(_user: &U) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        Some(async {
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
        Ok(SourcePage {
            rows: tasks
                .into_iter()
                .skip(usize::try_from(query.offset())?)
                .take(usize::try_from(query.per_page)?)
                .collect(),
            total: Some(total),
        })
    }
}
