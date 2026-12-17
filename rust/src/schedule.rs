use halogen::form::Form;
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Badge, Color, HasColor, HasOptions, Icon, PageTable};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use spatie_schedule_monitor::{Health, MonitoredTask, ScheduleMonitor, TaskState, TaskStatus};

use crate::{OperationsPolicy, OperationsUser};

/// How a scheduled task does.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, halogen::HasLabel, HasColor,
)]
#[serde(rename_all = "snake_case")]
pub enum TaskHealth {
    #[color(Success)]
    Healthy,
    #[color(Info)]
    Running,
    #[color(Danger)]
    Failed,
    #[color(Danger)]
    Late,
    /// The monitor's table doesn't hold every task until `schedule-monitor:sync` runs.
    #[color(Warning)]
    NotSynced,
}

impl TaskHealth {
    fn needs_someone(self) -> bool {
        matches!(self, Self::Failed | Self::Late)
    }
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

async fn tasks() -> laravel::Result<Vec<ScheduledTask>> {
    let monitor = laravel::resolve::<ScheduleMonitor>().await?;
    let states = monitor.tasks().await?;
    let is_synced = monitor
        .definitions()
        .all(|task| states.iter().any(|state| state.name == task.name()));
    // The monitor answers for no task while one is missing.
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
    title = "Schedule",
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
                TextColumn::new(ScheduledTask::name).label("Task"),
                TextColumn::new(ScheduledTask::health)
                    .badge()
                    .labels(TaskHealth::options())
                    .colors(TaskHealth::colors()),
                TextColumn::new(ScheduledTask::expression).label("Runs"),
                TextColumn::new(ScheduledTask::last_finished_at)
                    .label("Last finished")
                    .since()
                    .placeholder("Never"),
                TextColumn::new(ScheduledTask::next_due_at)
                    .label("Next due")
                    .date_time()
                    .placeholder("Run schedule-monitor:sync"),
            ))
            .empty_state_heading("No tasks")
            .empty_state_description("The schedule monitor follows none.")
            .empty_state_icon(Icon::CalendarClock)
            .paginated([25, 50, 100]);
        Some(PageTable::source(ScheduledTasks, table))
    }

    fn navigation_badge(_user: &U) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        Some(async {
            let count = tasks().await?.iter().filter(|task| task.health.needs_someone()).count();
            Ok((count > 0).then(|| Badge::new(count).color(Color::Danger)))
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
