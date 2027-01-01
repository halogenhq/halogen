use halogen::action::{ActionName, Actions};
use halogen::entries::{Infolist, RepeatableEntry, TableColumn, TextEntry};
use halogen::store::{Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Action, HasColor, HasOptions, Icon, schema};
use laravel::db::Json;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::runs::{FinishedJob, RunKind, RunOutcome, names, took};
use crate::{OperationsPolicy, OperationsUser};

// Its actions' events name the resource by it, so it is one that an application's own resource hardly takes.
pub(crate) const SLUG: &str = "operations-tasks";

const SHOWN_RUNS: u64 = 25;

/// The tasks that the application lets its staff start, in the order of the Tasks page.
pub struct Tasks<U: OperationsUser> {
    actions: Actions<TaskResource<U>>,
    names: Vec<&'static str>,
    queuing: Vec<&'static str>,
}

impl<U: OperationsUser> Default for Tasks<U> {
    fn default() -> Self {
        Self {
            actions: Actions::new(),
            names: Vec::new(),
            queuing: Vec::new(),
        }
    }
}

impl<U: OperationsUser> Tasks<U> {
    /// Adds the action `A`, a queued one on the plugin's [`Task`], whose `authorize` says who starts it. The page shows
    /// it on its own row, whatever its definition's `visible_with` says.
    pub fn add<A>(mut self) -> Self
    where
        A: Action<Model = Task, User = U>,
    {
        self.names.push(<A as ActionName>::NAME);
        self.actions = self
            .actions
            .add_with::<A>(|definition| definition.visible_with(|task: &Task| task.name == <A as ActionName>::NAME));
        self
    }

    /// Adds the action `A` as [`add`](Self::add) does, for one that puts its work on a queue and ends before it: its
    /// runs read Queued in place of Succeeded.
    pub fn add_queuing<A>(mut self) -> Self
    where
        A: Action<Model = Task, User = U>,
    {
        self.queuing.push(<A as ActionName>::NAME);
        self.add::<A>()
    }

    pub(crate) fn queuing(&self) -> impl Iterator<Item = &'static str> {
        self.queuing.iter().copied()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    fn definitions(&self) -> Vec<schema::Action> {
        self.actions
            .to_schema()
            .iter()
            .flat_map(schema::ActionItem::actions)
            .cloned()
            .collect()
    }

    /// The first task that runs in the request, which the page can't follow.
    pub(crate) fn unqueued(&self) -> Option<String> {
        self.definitions()
            .into_iter()
            .find(|action| !action.queued)
            .map(|action| action.name)
    }
}

/// A run of a task.
#[derive(Clone, Serialize, Deserialize, halogen::Input)]
pub struct TaskRun {
    pub outcome: RunOutcome,
    pub started_at: Option<Timestamp>,
    pub took: Option<String>,
    pub started_by: Option<String>,
}

/// Work that the application names and its staff starts. Its action is an `impl halogen::Action` on it.
#[derive(halogen::Row, Serialize, Clone)]
pub struct Task {
    /// The name of the task's action.
    #[row(key)]
    pub name: String,
    pub label: String,
    /// What the action's confirmation says.
    pub description: Option<String>,
    pub outcome: Option<RunOutcome>,
    pub last_run_at: Option<Timestamp>,
    pub started_by: Option<String>,
    /// The newest runs, on the task's own page alone.
    pub runs: Json<Vec<TaskRun>>,
}

/// The tasks that [`OperationsUser::tasks`] names, each with its runs under the request's tenant.
pub struct TaskList;

async fn task<U: OperationsUser>(action: schema::Action, runs: u64) -> laravel::Result<Task> {
    let (panel, tenant) = (halogen::panel::<U>().await?.path().to_owned(), halogen::tenancy::id());
    let runs = FinishedJob::query()
        .filter(FinishedJob::kind.eq(RunKind::Task))
        .filter(FinishedJob::name.eq(action.name.as_str()))
        .filter(FinishedJob::panel.eq(Some(panel)))
        .filter(FinishedJob::tenant.eq(tenant))
        .order_by(FinishedJob::id.desc())
        .limit(runs)
        .get()
        .await?;
    let names = names::<U>(runs.iter().filter_map(|run| run.user_id.clone()).collect()).await?;
    let runs: Vec<TaskRun> = runs
        .into_iter()
        .map(|run| TaskRun {
            outcome: shown(&run),
            started_at: run.started_at.or(run.finished_at),
            took: run.duration_ms.map(took),
            started_by: run.user_id.and_then(|key| names.get(&key).cloned()),
        })
        .collect();
    let last = runs.first();
    Ok(Task {
        name: action.name,
        label: action.label,
        description: action.modal_description,
        outcome: last.map(|run| run.outcome),
        last_run_at: last.and_then(|run| run.started_at),
        started_by: last.and_then(|run| run.started_by.clone()),
        runs: Json(runs),
    })
}

// A run without an end after a day lost its worker, and `halogen:prune` hasn't ended it.
fn shown(run: &FinishedJob) -> RunOutcome {
    let is_lost = run.finished_at.is_none()
        && run
            .started_at
            .is_some_and(|at| at < (laravel::now() - 1.day()).timestamp());
    if is_lost { RunOutcome::Failed } else { run.outcome }
}

impl<U: OperationsUser> TableSource<U> for TaskList {
    type Row = Task;

    const SORTABLE: &'static [&'static str] = &["name"];

    // In the application's order, whatever the sort.
    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<Task>> {
        let actions = U::tasks(Tasks::default()).definitions();
        let total = actions.len() as u64;
        let mut tasks = Vec::new();
        for action in actions
            .into_iter()
            .skip(usize::try_from(query.offset())?)
            .take(usize::try_from(query.per_page)?)
        {
            tasks.push(task::<U>(action, 1).await?);
        }
        Ok(SourcePage::new(tasks).total(total))
    }
}

impl<U: OperationsUser> RecordStore<U> for TaskList {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Exists];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<Task>> {
        match named::<U>(key) {
            Some(action) => Ok(Some(task::<U>(action, SHOWN_RUNS).await?)),
            None => Ok(None),
        }
    }

    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        Ok(named::<U>(key).is_some())
    }
}

fn named<U: OperationsUser>(name: &str) -> Option<schema::Action> {
    U::tasks(Tasks::default())
        .definitions()
        .into_iter()
        .find(|action| action.name == name)
}

#[halogen::resource(
    store = TaskList,
    policy = OperationsPolicy,
    configuration = halogen::Placement,
    slug = "operations-tasks",
    model_label = "task",
    plural_model_label = "tasks",
    navigation_label = "Tasks",
    record_title_attribute = Task::label,
    navigation_icon = Icon::CirclePlay,
    navigation_sort = 6,
    without_create_page,
    without_edit_page
)]
impl<U: OperationsUser> halogen::StoreHooks for TaskResource<U> {
    fn table(table: Table<Task>) -> Table<Task> {
        table
            .columns((
                TextColumn::new(Task::label)
                    .label("Task")
                    .description(Task::description),
                TextColumn::new(Task::last_run_at)
                    .label("Last run")
                    .since()
                    .date_time_tooltip()
                    .placeholder("Never"),
                TextColumn::new(Task::outcome)
                    .label("Outcome")
                    .badge()
                    .labels(RunOutcome::options())
                    .colors(RunOutcome::colors()),
                TextColumn::new(Task::started_by).label("Started by"),
            ))
            .poll(10.seconds())
            .empty_state_heading("No tasks")
            .empty_state_icon(Icon::CirclePlay)
            .paginated([25, 50, 100])
    }

    fn infolist(infolist: Infolist<Task>) -> Infolist<Task> {
        infolist.components((
            TextEntry::new(Task::description)
                .label("Description")
                .column_span_full()
                .placeholder("None"),
            RepeatableEntry::new(Task::runs)
                .label("Newest runs")
                .column_span_full()
                .schema((
                    TextEntry::new(TaskRun::started_at).date_time(),
                    TextEntry::new(TaskRun::outcome)
                        .badge()
                        .labels(RunOutcome::options())
                        .colors(RunOutcome::colors()),
                    TextEntry::new(TaskRun::took).placeholder("Unknown"),
                    TextEntry::new(TaskRun::started_by).placeholder("Unknown"),
                ))
                .table([
                    TableColumn::new("Started"),
                    TableColumn::new("Outcome"),
                    TableColumn::new("Took"),
                    TableColumn::new("Started by"),
                ]),
        ))
    }

    fn record_actions(_actions: Actions<Self>) -> Actions<Self> {
        U::tasks(Tasks::default()).actions
    }

    fn view_header_actions(_actions: Actions<Self>) -> Actions<Self> {
        U::tasks(Tasks::default()).actions
    }
}
