use std::str::FromStr;

use halogen::action::{Actions, BulkActions, ViewAction};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::Form;
use halogen::i18n::Catalog;
use halogen::store::{Capability, RecordStore};
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Color, HasColor, HasOptions, Icon};
use laravel::auth::Access;
use laravel::db::{self, Builder, FromRow, col};
use laravel::queue::{self, BatchId};
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::{OperationsPolicy, OperationsText, OperationsUser, Placement};

/// How far a batch has come.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, halogen::HasLabel, HasColor,
)]
#[serde(rename_all = "snake_case")]
pub enum BatchState {
    #[label(OperationsText::BatchesRunning)]
    #[color(Info)]
    Running,
    #[label(OperationsText::BatchesFinished)]
    #[color(Success)]
    Finished,
    /// A job failed for good, and a retry of it hasn't succeeded yet.
    #[label(OperationsText::BatchesFailing)]
    #[color(Danger)]
    Failing,
    #[label(OperationsText::BatchesCancelled)]
    #[color(Gray)]
    Cancelled,
}

impl BatchState {
    // A batch that lets its jobs fail may finish with failed jobs, which still wait for a retry.
    fn of(cancelled: bool, finished: bool, failed_jobs: u64) -> Self {
        match (cancelled, failed_jobs, finished) {
            (true, ..) => Self::Cancelled,
            (_, 1.., _) => Self::Failing,
            (_, _, true) => Self::Finished,
            _ => Self::Running,
        }
    }
}

/// A batch of queued jobs, as it was read.
#[derive(halogen::Row, Serialize, Clone)]
pub struct Batch {
    #[row(key)]
    pub id: String,
    pub name: Option<String>,
    pub state: BatchState,
    /// The percentage of the jobs that succeeded or were skipped, as laravel-rust rounds it.
    pub progress: u8,
    pub total_jobs: u64,
    pub failed_jobs: u64,
    pub created_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    /// The command that queues the batch's failed jobs again, or none when it has none.
    pub retry: Option<String>,
}

impl Batch {
    fn new(found: &queue::Batch) -> Self {
        let state = BatchState::of(found.is_cancelled(), found.is_finished(), found.failed_jobs());
        Self {
            id: found.id().to_string(),
            name: found.name().map(str::to_owned),
            state,
            progress: found.progress(),
            total_jobs: found.total_jobs(),
            failed_jobs: found.failed_jobs(),
            created_at: found.created_at(),
            finished_at: found.finished_at(),
            retry: (found.has_failures() && state != BatchState::Cancelled)
                .then(|| format!("queue:retry-batch {}", found.id())),
        }
    }
}

#[derive(FromRow)]
struct Record {
    id: String,
    name: Option<String>,
    total_jobs: i64,
    pending_jobs: i64,
    failed_jobs: i64,
    created_at: Timestamp,
    cancelled_at: Option<Timestamp>,
    finished_at: Option<Timestamp>,
}

// A listed batch, read from its row: laravel-rust reads one batch at a time, with `find_batch`, whose progress the
// list rounds alike.
impl TryFrom<Record> for Batch {
    type Error = laravel::Error;

    fn try_from(record: Record) -> laravel::Result<Self> {
        let total = u64::try_from(record.total_jobs)?;
        let failed = u64::try_from(record.failed_jobs)?;
        let processed = total.saturating_sub(u64::try_from(record.pending_jobs)?);
        let state = BatchState::of(record.cancelled_at.is_some(), record.finished_at.is_some(), failed);
        Ok(Self {
            progress: match total {
                0 => 0,
                total => u8::try_from((processed * 100 + total / 2) / total)?,
            },
            retry: (failed > 0 && state != BatchState::Cancelled).then(|| format!("queue:retry-batch {}", record.id)),
            id: record.id,
            name: record.name,
            state,
            total_jobs: total,
            failed_jobs: failed,
            created_at: record.created_at,
            finished_at: record.finished_at,
        })
    }
}

// The table that the application's queue configuration names.
fn batches() -> laravel::Result<Builder> {
    let config = &laravel::config().queue.batches;
    Ok(match &config.connection {
        Some(connection) => db::connection(connection)?.table(config.table.clone()),
        None => db::table(config.table.clone()),
    })
}

/// The batches of queued jobs, newest first.
pub struct Batches;

impl<U: OperationsUser> TableSource<U> for Batches {
    type Row = Batch;

    const SORTABLE: &'static [&'static str] = &["id", "created_at"];
    const SEARCHABLE: bool = true;

    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<Batch>> {
        let batches = match &query.search {
            Some(search) => batches()?.filter(col("name").contains(search)),
            None => batches()?,
        };
        let total = batches.clone().count().await?;
        let batches = query.sort.iter().fold(batches, |batches, (column, direction)| {
            batches.order_by(match direction {
                SortDirection::Asc => col(*column).asc(),
                SortDirection::Desc => col(*column).desc(),
            })
        });
        let records: Vec<Record> = batches.offset(query.offset()).limit(query.per_page).get().await?;
        Ok(SourcePage {
            rows: records
                .into_iter()
                .map(Batch::try_from)
                .collect::<laravel::Result<_>>()?,
            total: Some(total),
        })
    }
}

impl<U: OperationsUser> RecordStore<U> for Batches {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Exists];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<Batch>> {
        let Ok(id) = BatchId::from_str(key) else {
            return Ok(None);
        };
        Ok(queue::find_batch(id).await?.as_ref().map(Batch::new))
    }

    // Whoever may list the batches finds every one, so one that `find` doesn't give is pruned.
    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        Ok(batches()?.filter(col("id").eq(key)).count().await? > 0)
    }
}

#[halogen::resource(
    store = Batches,
    policy = OperationsPolicy,
    configuration = Placement,
    model_label = OperationsText::BatchesModel,
    plural_model_label = OperationsText::BatchesModels,
    navigation_label = OperationsText::BatchesNavigation,
    record_title_attribute = Batch::name,
    navigation_icon = Icon::Boxes,
    navigation_sort = 3,
    without_create_page,
    without_edit_page
)]
impl<U: OperationsUser> halogen::StoreHooks for BatchResource<U> {
    fn form(form: Form<Batch>) -> Form<Batch> {
        form
    }

    fn table(table: Table<Batch>) -> Table<Batch> {
        table
            .columns((
                TextColumn::new(Batch::name)
                    .label(OperationsText::BatchesName)
                    .placeholder(OperationsText::BatchesUnnamed)
                    .searchable(),
                TextColumn::new(Batch::state)
                    .label(OperationsText::BatchesState)
                    .badge()
                    .labels(BatchState::options())
                    .colors(BatchState::colors()),
                TextColumn::new(Batch::progress)
                    .label(OperationsText::BatchesProgress)
                    .suffix(OperationsText::UnitsPercent),
                TextColumn::new(Batch::total_jobs).label(OperationsText::BatchesJobs),
                TextColumn::new(Batch::failed_jobs).label(OperationsText::BatchesFailed),
                TextColumn::new(Batch::created_at)
                    .label(OperationsText::BatchesDispatched)
                    .since()
                    .date_time_tooltip()
                    .sortable(),
            ))
            .default_sort(Batch::created_at, SortDirection::Desc)
            .poll(10.seconds())
            .empty_state_heading(OperationsText::BatchesEmptyHeading)
            .empty_state_icon(Icon::Boxes)
            .paginated([25, 50, 100])
    }

    fn infolist(infolist: Infolist<Batch>) -> Infolist<Batch> {
        infolist.components((
            TextEntry::new(Batch::name)
                .label(OperationsText::BatchesName)
                .placeholder(OperationsText::BatchesUnnamed),
            TextEntry::new(Batch::state)
                .label(OperationsText::BatchesState)
                .badge()
                .labels(BatchState::options())
                .colors(BatchState::colors()),
            TextEntry::new(Batch::progress)
                .label(OperationsText::BatchesProgress)
                .suffix(OperationsText::UnitsPercent),
            TextEntry::new(Batch::total_jobs).label(OperationsText::BatchesJobs),
            TextEntry::new(Batch::failed_jobs).label(OperationsText::BatchesFailed),
            TextEntry::new(Batch::created_at)
                .label(OperationsText::BatchesDispatched)
                .date_time(),
            TextEntry::new(Batch::finished_at)
                .label(OperationsText::BatchesFinishedAt)
                .date_time()
                .placeholder(OperationsText::PlaceholdersNotYet),
            TextEntry::new(Batch::retry)
                .label(OperationsText::BatchesCommand)
                .copyable()
                .placeholder(OperationsText::BatchesNoFailure),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<CancelBatch>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
    }

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<CancelBatch>()
    }
}

/// Cancels a batch: its jobs that haven't run are skipped.
#[derive(Action)]
pub struct CancelBatch;

impl<U: OperationsUser> Action<BatchResource<U>> for CancelBatch {
    type Input = ();

    fn definition(definition: ActionDefinition<Batch, ()>) -> ActionDefinition<Batch, ()> {
        definition
            .label(OperationsText::ActionsCancel)
            .icon(Icon::Ban)
            .color(Color::Danger)
            .destructive()
            .requires_confirmation()
            .modal_description(OperationsText::BatchesCancelDescription)
            .visible_with(|batch| matches!(batch.state, BatchState::Running | BatchState::Failing))
    }

    async fn authorize(user: &U, _batch: &Batch) -> laravel::Result<Access> {
        Ok(OperationsPolicy::manage(user))
    }

    async fn handle(batch: &mut Batch, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        queue::cancel_batch(BatchId::from_str(&batch.id)?).await?;
        batch.state = BatchState::Cancelled;
        Ok(ActionResult::success(OperationsText::BatchesCancelDone.message()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batch(pending_jobs: i64, failed_jobs: i64, cancelled: bool, finished: bool) -> Batch {
        let now = Timestamp::UNIX_EPOCH;
        Batch::try_from(Record {
            id: "a".to_owned(),
            name: None,
            total_jobs: 8,
            pending_jobs,
            failed_jobs,
            created_at: now,
            cancelled_at: cancelled.then_some(now),
            finished_at: finished.then_some(now),
        })
        .expect("a batch")
    }

    #[test]
    fn a_listed_batch_tells_its_state_its_progress_and_its_retry() {
        let running = batch(5, 0, false, false);
        assert_eq!(
            (running.state, running.progress, running.retry),
            (BatchState::Running, 38, None)
        );
        let failing = batch(2, 2, false, false);
        assert_eq!(failing.state, BatchState::Failing);
        assert_eq!(failing.retry.as_deref(), Some("queue:retry-batch a"));
        assert_eq!(batch(0, 0, false, true).state, BatchState::Finished);
        assert_eq!(batch(0, 1, false, true).state, BatchState::Failing);
        let cancelled = batch(2, 2, true, true);
        assert_eq!((cancelled.state, cancelled.retry), (BatchState::Cancelled, None));
    }
}
