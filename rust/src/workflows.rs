use std::collections::BTreeMap;
use std::str::FromStr;

use halogen::action::{Actions, BulkActions, ViewAction};
use halogen::entries::{Infolist, KeyValueEntry, RepeatableEntry, TableColumn, TextEntry};
use halogen::form::Form;
use halogen::i18n::Catalog;
use halogen::store::{Capability, RecordStore};
use halogen::table::{SelectFilter, SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Color, HasColor, HasOptions, Icon};
use laravel::auth::Access;
use laravel::db::Json;
use laravel::time::{Timestamp, ToSpan};
use laravel::workflow::store::EntryStatus;
use laravel::workflow::{self, RunId, RunInfo, RunSummary, Status, StepInfo};
use serde::{Deserialize, Serialize};

use crate::{OperationsPolicy, OperationsText, OperationsUser, Placement};

// The store gives its newest runs, up to a limit and from no cursor, so each page reads the ones before it.
const MOST_RUNS: usize = 500;

/// How far a run has come.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, halogen::HasLabel, HasColor,
)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    #[label(OperationsText::RunsPending)]
    #[color(Gray)]
    Pending,
    #[label(OperationsText::RunsRunning)]
    #[color(Info)]
    Running,
    #[label(OperationsText::RunsWaiting)]
    #[color(Warning)]
    Waiting,
    #[label(OperationsText::RunsCompleted)]
    #[color(Success)]
    Completed,
    #[label(OperationsText::RunsFailed)]
    #[color(Danger)]
    Failed,
    #[label(OperationsText::RunsCancelled)]
    #[color(Gray)]
    Cancelled,
}

impl From<Status> for RunStatus {
    fn from(status: Status) -> Self {
        match status {
            Status::Pending => Self::Pending,
            Status::Waiting => Self::Waiting,
            Status::Completed => Self::Completed,
            Status::Failed => Self::Failed,
            Status::Cancelled => Self::Cancelled,
            // A status that the framework adds is one of a run that goes on, whose cancel checks it again.
            _ => Self::Running,
        }
    }
}

impl From<RunStatus> for Status {
    fn from(status: RunStatus) -> Self {
        match status {
            RunStatus::Pending => Self::Pending,
            RunStatus::Running => Self::Running,
            RunStatus::Waiting => Self::Waiting,
            RunStatus::Completed => Self::Completed,
            RunStatus::Failed => Self::Failed,
            RunStatus::Cancelled => Self::Cancelled,
        }
    }
}

/// How far a step, a sleep or a wait has come.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, halogen::HasLabel, HasColor,
)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    /// A step that runs or will be tried again, a sleep that hasn't ended, or a wait that nothing resumed.
    #[label(OperationsText::RunsPending)]
    #[color(Gray)]
    Pending,
    #[label(OperationsText::RunsCompleted)]
    #[color(Success)]
    Completed,
    /// A step that is out of tries.
    #[label(OperationsText::RunsFailed)]
    #[color(Danger)]
    Failed,
}

impl From<EntryStatus> for StepStatus {
    fn from(status: EntryStatus) -> Self {
        match status {
            EntryStatus::Completed => Self::Completed,
            EntryStatus::Failed => Self::Failed,
            // A status that the framework adds is one of an entry that hasn't ended.
            _ => Self::Pending,
        }
    }
}

/// A step, a sleep or a wait of a run, without what it returned.
#[derive(Clone, Serialize, Deserialize, halogen::Input)]
pub struct Step {
    pub name: String,
    pub status: StepStatus,
    pub tries: i64,
    pub error: Option<String>,
}

impl From<&StepInfo> for Step {
    fn from(step: &StepInfo) -> Self {
        Self {
            name: step.name().to_owned(),
            status: step.status().into(),
            tries: i64::from(step.tries()),
            error: step.error().map(str::to_owned),
        }
    }
}

/// A run of a workflow. Its input and its output stay out, since they may hold a customer's data.
#[derive(halogen::Row, Serialize, Clone)]
pub struct WorkflowRun {
    #[row(key)]
    pub id: String,
    pub workflow: String,
    pub status: RunStatus,
    pub created_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub wake_at: Option<Timestamp>,
    pub attributes: Json<BTreeMap<String, String>>,
    /// Whether it is a panel's import, which only its owner resumes.
    pub is_import: bool,
    /// The error that it failed with, or why it was cancelled, on its own page alone.
    pub error: Option<String>,
    /// On its own page alone.
    pub steps: Json<Vec<Step>>,
}

// "Try again" of a panel's import checks whose it is and that its file is kept, which a retry here wouldn't.
fn is_import(attributes: &BTreeMap<String, String>) -> bool {
    ["import", "rows", "list"]
        .iter()
        .all(|attribute| attributes.contains_key(*attribute))
}

impl WorkflowRun {
    fn goes_on(&self) -> bool {
        matches!(
            self.status,
            RunStatus::Pending | RunStatus::Running | RunStatus::Waiting
        )
    }
}

impl From<RunSummary> for WorkflowRun {
    fn from(run: RunSummary) -> Self {
        Self {
            id: run.id.to_string(),
            workflow: run.workflow,
            status: run.status.into(),
            created_at: run.created_at,
            finished_at: run.finished_at,
            wake_at: run.wake_at,
            is_import: is_import(&run.attributes),
            attributes: Json(run.attributes),
            error: None,
            steps: Json(Vec::new()),
        }
    }
}

impl From<&RunInfo> for WorkflowRun {
    fn from(run: &RunInfo) -> Self {
        Self {
            id: run.id().to_string(),
            workflow: run.workflow().to_owned(),
            status: run.status().into(),
            created_at: run.created_at(),
            finished_at: run.finished_at(),
            wake_at: run.wake_at(),
            is_import: is_import(run.attributes()),
            attributes: Json(run.attributes().clone()),
            error: run.error().map(str::to_owned),
            steps: Json(run.steps().iter().map(Step::from).collect()),
        }
    }
}

/// The newest runs of the application's workflows.
pub struct WorkflowRuns;

impl<U: OperationsUser> TableSource<U> for WorkflowRuns {
    type Row = WorkflowRun;

    const SORTABLE: &'static [&'static str] = &["id"];
    const FILTERABLE: &'static [&'static str] = &["status"];

    // A page reads one run more than it shows, so that a full page knows whether another follows it.
    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<WorkflowRun>> {
        let (offset, per_page) = (usize::try_from(query.offset())?, usize::try_from(query.per_page)?);
        let newest_first = !matches!(query.sort.first(), Some((_, SortDirection::Asc)));
        let limit = if newest_first {
            offset.saturating_add(per_page).saturating_add(1).min(MOST_RUNS)
        } else {
            MOST_RUNS
        };
        let runs = match query.filters.get("status").and_then(|status| status.as_str()) {
            Some(status) => workflow::runs().status(status_named(status)?),
            None => workflow::runs(),
        };
        let mut runs = runs.limit(limit).await?;
        let total = (runs.len() < limit || limit == MOST_RUNS).then_some(runs.len() as u64);
        if !newest_first {
            runs.reverse();
        }
        Ok(SourcePage {
            rows: runs
                .into_iter()
                .skip(offset)
                .take(per_page)
                .map(WorkflowRun::from)
                .collect(),
            total,
        })
    }
}

fn status_named(name: &str) -> laravel::Result<Status> {
    let status: RunStatus = serde_json::from_value(name.into()).map_err(|_| laravel::abort(422))?;
    Ok(status.into())
}

impl<U: OperationsUser> RecordStore<U> for WorkflowRuns {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Exists];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<WorkflowRun>> {
        let Ok(id) = RunId::from_str(key) else {
            return Ok(None);
        };
        Ok(workflow::find(id).await?.as_ref().map(WorkflowRun::from))
    }

    // Whoever may list the runs finds every one, so one that `find` doesn't give is pruned.
    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        let Ok(id) = RunId::from_str(key) else {
            return Ok(false);
        };
        Ok(workflow::find(id).await?.is_some())
    }
}

#[halogen::resource(
    store = WorkflowRuns,
    policy = OperationsPolicy,
    configuration = Placement,
    model_label = OperationsText::RunsModel,
    plural_model_label = OperationsText::RunsModels,
    navigation_label = OperationsText::RunsNavigation,
    record_title_attribute = WorkflowRun::workflow,
    navigation_icon = Icon::Workflow,
    navigation_sort = 4,
    without_create_page,
    without_edit_page
)]
impl<U: OperationsUser> halogen::StoreHooks for WorkflowRunResource<U> {
    fn form(form: Form<WorkflowRun>) -> Form<WorkflowRun> {
        form
    }

    fn table(table: Table<WorkflowRun>) -> Table<WorkflowRun> {
        table
            .description(OperationsText::RunsDescription)
            .columns((
                TextColumn::new(WorkflowRun::workflow).label(OperationsText::RunsWorkflow),
                TextColumn::new(WorkflowRun::status)
                    .label(OperationsText::RunsStatus)
                    .badge()
                    .labels(RunStatus::options())
                    .colors(RunStatus::colors()),
                TextColumn::new(WorkflowRun::created_at)
                    .label(OperationsText::RunsStarted)
                    .since()
                    .date_time_tooltip(),
                TextColumn::new(WorkflowRun::finished_at)
                    .label(OperationsText::RunsEnded)
                    .since()
                    .date_time_tooltip()
                    .placeholder(OperationsText::PlaceholdersNotYet),
            ))
            .filters((SelectFilter::new(WorkflowRun::status)
                .label(OperationsText::RunsStatus)
                .enum_options(),))
            .default_sort(WorkflowRun::id, SortDirection::Desc)
            .poll(10.seconds())
            .empty_state_heading(OperationsText::RunsEmptyHeading)
            .empty_state_icon(Icon::Workflow)
            .paginated([25, 50, 100])
    }

    fn infolist(infolist: Infolist<WorkflowRun>) -> Infolist<WorkflowRun> {
        infolist.components((
            TextEntry::computed("resumed_by", |_: &WorkflowRun| {
                OperationsText::RunsImportDescription.message()
            })
            .label(OperationsText::RunsImportHeading)
            .icon(Icon::Info)
            .column_span_full()
            .visible_with(|run| run.is_import),
            TextEntry::new(WorkflowRun::workflow).label(OperationsText::RunsWorkflow),
            TextEntry::new(WorkflowRun::status)
                .label(OperationsText::RunsStatus)
                .badge()
                .labels(RunStatus::options())
                .colors(RunStatus::colors()),
            TextEntry::new(WorkflowRun::created_at)
                .label(OperationsText::RunsStarted)
                .date_time(),
            TextEntry::new(WorkflowRun::finished_at)
                .label(OperationsText::RunsEnded)
                .date_time()
                .placeholder(OperationsText::PlaceholdersNotYet),
            TextEntry::new(WorkflowRun::wake_at)
                .label(OperationsText::RunsWakes)
                .date_time()
                .placeholder(OperationsText::RunsNothingScheduled),
            KeyValueEntry::new(WorkflowRun::attributes).label(OperationsText::RunsAttributes),
            TextEntry::new(WorkflowRun::error)
                .label(OperationsText::RunsError)
                .column_span_full()
                .placeholder(OperationsText::RunsNoError),
            RepeatableEntry::new(WorkflowRun::steps)
                .label(OperationsText::RunsSteps)
                .column_span_full()
                .schema((
                    TextEntry::new(Step::name),
                    TextEntry::new(Step::status)
                        .badge()
                        .labels(StepStatus::options())
                        .colors(StepStatus::colors()),
                    TextEntry::new(Step::tries),
                    TextEntry::new(Step::error).placeholder(OperationsText::PlaceholdersNone),
                ))
                .table([
                    TableColumn::new(OperationsText::RunsStep),
                    TableColumn::new(OperationsText::RunsStatus),
                    TableColumn::new(OperationsText::RunsTries),
                    TableColumn::new(OperationsText::RunsError),
                ]),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<RetryRun>().add::<CancelRun>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
    }

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<RetryRun>().add::<CancelRun>()
    }
}

/// Goes on with a failed run from the step that failed.
#[derive(Action)]
pub struct RetryRun;

impl<U: OperationsUser> Action<WorkflowRunResource<U>> for RetryRun {
    type Input = ();

    fn definition(definition: ActionDefinition<WorkflowRun, ()>) -> ActionDefinition<WorkflowRun, ()> {
        definition
            .label(OperationsText::ActionsRetry)
            .icon(Icon::RotateCcw)
            .requires_confirmation()
            .modal_description(OperationsText::RunsRetryDescription)
            .visible_with(|run| run.status == RunStatus::Failed && !run.is_import)
    }

    async fn authorize(user: &U, _run: &WorkflowRun) -> laravel::Result<Access> {
        Ok(OperationsPolicy::manage(user))
    }

    async fn handle(run: &mut WorkflowRun, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        if !workflow::retry(RunId::from_str(&run.id)?).await? {
            return Ok(ActionResult::danger(OperationsText::RunsRetryRefused.message()));
        }
        run.status = RunStatus::Pending;
        Ok(ActionResult::success(OperationsText::RunsRetryDone.message()))
    }
}

/// Stops a run that hasn't ended.
#[derive(Action)]
pub struct CancelRun;

impl<U: OperationsUser> Action<WorkflowRunResource<U>> for CancelRun {
    type Input = ();

    fn definition(definition: ActionDefinition<WorkflowRun, ()>) -> ActionDefinition<WorkflowRun, ()> {
        definition
            .label(OperationsText::ActionsCancel)
            .icon(Icon::Ban)
            .color(Color::Danger)
            .destructive()
            .requires_confirmation()
            .modal_description(OperationsText::RunsCancelDescription)
            .visible_with(|run| run.goes_on() && !run.is_import)
    }

    async fn authorize(user: &U, _run: &WorkflowRun) -> laravel::Result<Access> {
        Ok(OperationsPolicy::manage(user))
    }

    async fn handle(run: &mut WorkflowRun, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        if !workflow::cancel(RunId::from_str(&run.id)?).await? {
            return Ok(ActionResult::danger(OperationsText::RunsCancelRefused.message()));
        }
        run.status = RunStatus::Cancelled;
        Ok(ActionResult::success(OperationsText::RunsCancelDone.message()))
    }
}
