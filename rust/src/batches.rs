use std::str::FromStr;

use halogen::action::{Actions, BulkActions, ViewAction};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::Form;
use halogen::store::{Capability, RecordStore};
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Color, HasColor, HasOptions, Icon};
use laravel::auth::Access;
use laravel::db::{self, Builder, FromRow, col};
use laravel::queue::{self, BatchId};
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::{OperationsPolicy, OperationsUser, Placement};

/// How far a batch has come.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, halogen::HasLabel, HasColor,
)]
#[serde(rename_all = "snake_case")]
pub enum BatchState {
    #[color(Info)]
    Running,
    #[color(Success)]
    Finished,
    /// A job that failed for good keeps a batch open until a retry of it succeeds.
    #[color(Danger)]
    Failing,
    #[color(Gray)]
    Cancelled,
}

/// A batch of queued jobs, as it was read.
#[derive(halogen::Row, Serialize, Clone)]
pub struct Batch {
    #[row(key)]
    pub id: String,
    pub name: String,
    pub state: BatchState,
    /// The percentage of the jobs that succeeded or were skipped.
    pub progress: i64,
    pub total_jobs: i64,
    pub failed_jobs: i64,
    pub created_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    /// The command that queues the batch's failed jobs again, or none when it has none.
    pub retry: Option<String>,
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

impl From<Record> for Batch {
    fn from(record: Record) -> Self {
        let state = match &record {
            Record {
                cancelled_at: Some(_), ..
            } => BatchState::Cancelled,
            Record {
                finished_at: Some(_), ..
            } => BatchState::Finished,
            Record { failed_jobs: 1.., .. } => BatchState::Failing,
            _ => BatchState::Running,
        };
        let done = record.total_jobs - record.pending_jobs;
        Self {
            progress: if record.total_jobs > 0 {
                done * 100 / record.total_jobs
            } else {
                0
            },
            retry: (record.failed_jobs > 0 && state != BatchState::Cancelled)
                .then(|| format!("queue:retry-batch {}", record.id)),
            name: record.name.unwrap_or_else(|| "Unnamed".to_owned()),
            id: record.id,
            state,
            total_jobs: record.total_jobs,
            failed_jobs: record.failed_jobs,
            created_at: record.created_at,
            finished_at: record.finished_at,
        }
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
            rows: records.into_iter().map(Batch::from).collect(),
            total: Some(total),
        })
    }
}

impl<U: OperationsUser> RecordStore<U> for Batches {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<Batch>> {
        let record: Option<Record> = batches()?.filter(col("id").eq(key)).first().await?;
        Ok(record.map(Batch::from))
    }
}

#[halogen::resource(
    store = Batches,
    policy = OperationsPolicy,
    configuration = Placement,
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
                TextColumn::new(Batch::name).searchable(),
                TextColumn::new(Batch::state)
                    .badge()
                    .labels(BatchState::options())
                    .colors(BatchState::colors()),
                TextColumn::new(Batch::progress).suffix("%"),
                TextColumn::new(Batch::total_jobs).label("Jobs"),
                TextColumn::new(Batch::failed_jobs).label("Failed"),
                TextColumn::new(Batch::created_at)
                    .label("Dispatched")
                    .since()
                    .sortable(),
            ))
            .default_sort(Batch::created_at, SortDirection::Desc)
            .poll(10.seconds())
            .empty_state_heading("No batches")
            .empty_state_icon(Icon::Boxes)
            .paginated([25, 50, 100])
    }

    fn infolist(infolist: Infolist<Batch>) -> Infolist<Batch> {
        infolist.components((
            TextEntry::new(Batch::name),
            TextEntry::new(Batch::state)
                .badge()
                .labels(BatchState::options())
                .colors(BatchState::colors()),
            TextEntry::new(Batch::progress).suffix("%"),
            TextEntry::new(Batch::total_jobs).label("Jobs"),
            TextEntry::new(Batch::failed_jobs).label("Failed"),
            TextEntry::new(Batch::created_at).label("Dispatched").date_time(),
            TextEntry::new(Batch::finished_at)
                .label("Finished")
                .date_time()
                .placeholder("Not yet"),
            TextEntry::new(Batch::retry)
                .label("Queue its failed jobs again with")
                .copyable()
                .placeholder("No job failed"),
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
            .label("Cancel")
            .icon(Icon::Ban)
            .color(Color::Danger)
            .destructive()
            .requires_confirmation()
            .modal_description("The jobs that haven't run are skipped. Those already running finish.")
            .visible_with(|batch| matches!(batch.state, BatchState::Running | BatchState::Failing))
    }

    async fn authorize(user: &U, _batch: &Batch) -> laravel::Result<Access> {
        Ok(OperationsPolicy::manage(user))
    }

    async fn handle(batch: &mut Batch, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        queue::cancel_batch(BatchId::from_str(&batch.id)?).await?;
        batch.state = BatchState::Cancelled;
        Ok(ActionResult::success("The batch is cancelled."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batch(pending_jobs: i64, failed_jobs: i64, cancelled: bool, finished: bool) -> Batch {
        let now = Timestamp::UNIX_EPOCH;
        Batch::from(Record {
            id: "a".to_owned(),
            name: None,
            total_jobs: 8,
            pending_jobs,
            failed_jobs,
            created_at: now,
            cancelled_at: cancelled.then_some(now),
            finished_at: finished.then_some(now),
        })
    }

    #[test]
    fn a_batch_tells_its_state_its_progress_and_its_retry() {
        let running = batch(6, 0, false, false);
        assert_eq!(
            (running.name.as_str(), running.state, running.progress, running.retry),
            ("Unnamed", BatchState::Running, 25, None)
        );
        let failing = batch(2, 2, false, false);
        assert_eq!(failing.state, BatchState::Failing);
        assert_eq!(failing.retry.as_deref(), Some("queue:retry-batch a"));
        assert_eq!(batch(0, 0, false, true).state, BatchState::Finished);
        let cancelled = batch(2, 2, true, true);
        assert_eq!((cancelled.state, cancelled.retry), (BatchState::Cancelled, None));
    }
}
