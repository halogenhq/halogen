use std::marker::PhantomData;

use halogen::action::{Actions, BulkActions, DeleteAction, DeleteBulkAction, Fail, Skip, ViewAction};
use halogen::entries::{Infolist, TextEntry};
use halogen::store::{Capability, RecordStore};
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Badge, BulkAction, Color, Icon};
use laravel::auth::Access;
use laravel::config::queue::{DatabaseFailedJobs, FailedJobs as Kept};
use laravel::db::{self, Builder, FromRow, col};
use laravel::lang;
use laravel::queue::{self, JobId};
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;

use crate::{OperationsPolicy, OperationsUser};

/// A job that failed for good. Its payload stays out, since it may hold a reset link or a customer's
/// data.
#[derive(halogen::Row, Serialize, Clone)]
pub struct FailedJob {
    #[row(key)]
    pub job_id: String,
    /// What `queue:failed` calls the job, when its payload names it.
    pub job: Option<String>,
    pub connection: String,
    pub queue: String,
    pub error: String,
    pub failed_at: Timestamp,
}

#[derive(FromRow)]
struct Record {
    job_id: String,
    connection: String,
    queue: String,
    payload: String,
    error: String,
    failed_at: Timestamp,
}

impl From<Record> for FailedJob {
    fn from(record: Record) -> Self {
        Self {
            job: job_name(&record.payload),
            job_id: record.job_id,
            connection: record.connection,
            queue: record.queue,
            error: record.error,
            failed_at: record.failed_at,
        }
    }
}

// The name that `queue:failed` reads from the stored payload, which laravel-rust doesn't parse publicly.
fn job_name(payload: &str) -> Option<String> {
    let payload: Value = serde_json::from_str(payload).ok()?;
    ["display_name", "job"]
        .iter()
        .find_map(|key| payload[*key].as_str())
        .map(str::to_owned)
}

// The table that the application's queue configuration names, or none where it discards its failed jobs.
fn failed_jobs() -> laravel::Result<Option<Builder>> {
    let config = laravel::config();
    let Kept::Database(DatabaseFailedJobs { connection, table }) = &config.queue.failed else {
        return Ok(None);
    };
    Ok(Some(match connection {
        Some(connection) => db::connection(connection)?.table(table.clone()),
        None => db::table(table.clone()),
    }))
}

/// The jobs that failed for good, newest first.
pub struct FailedJobs;

impl<U: OperationsUser> TableSource<U> for FailedJobs {
    type Row = FailedJob;

    const SORTABLE: &'static [&'static str] = &["job_id", "failed_at"];
    const SEARCHABLE: bool = true;

    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<FailedJob>> {
        let Some(jobs) = failed_jobs()? else {
            return Ok(SourcePage {
                rows: Vec::new(),
                total: Some(0),
            });
        };
        let jobs = match &query.search {
            Some(search) => jobs.filter(col("queue").contains(search) | col("error").contains(search)),
            None => jobs,
        };
        let total = jobs.clone().count().await?;
        let jobs = query.sort.iter().fold(jobs, |jobs, (column, direction)| {
            jobs.order_by(match direction {
                SortDirection::Asc => col(*column).asc(),
                SortDirection::Desc => col(*column).desc(),
            })
        });
        let records: Vec<Record> = jobs.offset(query.offset()).limit(query.per_page).get().await?;
        Ok(SourcePage {
            rows: records.into_iter().map(FailedJob::from).collect(),
            total: Some(total),
        })
    }
}

impl<U: OperationsUser> RecordStore<U> for FailedJobs {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete, Capability::Exists];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<FailedJob>> {
        let Some(jobs) = failed_jobs()? else {
            return Ok(None);
        };
        let record: Option<Record> = jobs.filter(col("job_id").eq(key)).first().await?;
        Ok(record.map(FailedJob::from))
    }

    // Whoever may list the failed jobs finds every one, so one that `find` doesn't give is forgotten.
    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        let Some(jobs) = failed_jobs()? else {
            return Ok(false);
        };
        Ok(jobs.filter(col("job_id").eq(key)).count().await? > 0)
    }

    async fn delete(&self, key: &str, _user: &U) -> laravel::Result<()> {
        if let Some(jobs) = failed_jobs()? {
            jobs.filter(col("job_id").eq(key)).delete().await?;
        }
        Ok(())
    }
}

#[halogen::resource(
    store = FailedJobs,
    policy = OperationsPolicy,
    configuration = halogen::Placement,
    model_label = "failed job",
    plural_model_label = "failed jobs",
    navigation_label = "Failed jobs",
    record_title_attribute = FailedJob::job,
    navigation_icon = Icon::CircleX,
    navigation_sort = 2,
    without_create_page,
    without_edit_page
)]
impl<U: OperationsUser> halogen::StoreHooks for FailedJobResource<U> {
    fn table(table: Table<FailedJob>) -> Table<FailedJob> {
        table
            .columns((
                TextColumn::new(FailedJob::job).label("Job").placeholder("Unknown"),
                TextColumn::new(FailedJob::queue).label("Queue").badge().searchable(),
                TextColumn::new(FailedJob::connection).label("Connection"),
                TextColumn::new(FailedJob::failed_at)
                    .label("Failed at")
                    .since()
                    .date_time_tooltip()
                    .sortable(),
            ))
            .default_sort(FailedJob::failed_at, SortDirection::Desc)
            .search_placeholder("Search queues and errors")
            .empty_state_heading("No failed jobs")
            .empty_state_description("A job comes here once it has used up its tries.")
            .empty_state_icon(Icon::CircleCheck)
            .paginated([25, 50, 100])
    }

    fn infolist(infolist: Infolist<FailedJob>) -> Infolist<FailedJob> {
        infolist.components((
            TextEntry::new(FailedJob::job).label("Job").placeholder("Unknown"),
            TextEntry::new(FailedJob::queue).label("Queue"),
            TextEntry::new(FailedJob::connection).label("Connection"),
            TextEntry::new(FailedJob::failed_at).label("Failed at").date_time(),
            TextEntry::new(FailedJob::error).label("Error").column_span_full(),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<RetryJob<U>>().add::<DeleteAction>()
    }

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<RetryJob<U>>().add::<DeleteAction>()
    }

    // After an outage, hundreds of jobs fail at once, and those that aren't worth running again go together.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<RetryJobs<U>>().add::<DeleteBulkAction>()
    }

    async fn navigation_badge(_user: &U) -> laravel::Result<Option<Badge>> {
        let Some(jobs) = failed_jobs()? else {
            return Ok(None);
        };
        let count = jobs.count().await?;
        Ok((count > 0).then(|| Badge::new(count).color(Color::Danger)))
    }
}

enum Retried {
    Queued,
    Gone,
    // Another dispatch holds its unique lock, its batch is cancelled or its connection refuses it.
    Kept,
}

async fn retry(job: &FailedJob) -> Retried {
    let Ok(id) = job.job_id.parse::<JobId>() else {
        return Retried::Gone;
    };
    match queue::retry(id).await {
        Ok(true) => Retried::Queued,
        Ok(false) => Retried::Gone,
        Err(error) => {
            laravel::report(error);
            Retried::Kept
        }
    }
}

/// Queues a failed job again on its own connection and queue.
#[derive(Action)]
pub struct RetryJob<U>(PhantomData<fn() -> U>);

impl<U: OperationsUser> Action for RetryJob<U> {
    type Model = FailedJob;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<FailedJob, ()>) -> ActionDefinition<FailedJob, ()> {
        definition
            .label("Retry")
            .icon(Icon::RotateCcw)
            .requires_confirmation()
            .modal_description("The job runs again on its own queue, with all its tries.")
            // In a transaction, Laravel queues the job after the commit, too late to say that it couldn't.
            .without_database_transactions()
    }

    async fn authorize(user: &U, _job: &FailedJob) -> laravel::Result<Access> {
        Ok(OperationsPolicy::manage(user))
    }

    async fn handle(job: &mut FailedJob, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        Ok(match retry(job).await {
            Retried::Queued => ActionResult::success(lang::get!("The job is queued again.")),
            Retried::Gone => ActionResult::danger(lang::get!("The job is gone: it was retried or forgotten.")),
            Retried::Kept => ActionResult::danger(lang::get!(
                "The job wasn't queued again. Another dispatch may hold its unique lock, and the log has the error."
            )),
        })
    }
}

/// Queues the selected failed jobs again, as after an outage. One that can't be queued leaves the others to theirs.
#[derive(Action)]
pub struct RetryJobs<U>(PhantomData<fn() -> U>);

impl<U: OperationsUser> BulkAction for RetryJobs<U> {
    type Model = FailedJob;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<FailedJob, ()>) -> ActionDefinition<FailedJob, ()> {
        definition
            .label("Retry")
            .icon(Icon::RotateCcw)
            .requires_confirmation()
            .modal_description("Each job runs again on its own queue, with all its tries.")
            .without_database_transactions()
    }

    async fn authorize(user: &U, _job: &FailedJob) -> laravel::Result<Access> {
        Ok(OperationsPolicy::manage(user))
    }

    async fn handle(job: &mut FailedJob, _user: &U, _input: &()) -> laravel::Result<()> {
        match retry(job).await {
            Retried::Queued => Ok(()),
            Retried::Gone => Err(Skip(lang::get!("Retried or forgotten already")).into()),
            Retried::Kept => Err(Fail(lang::get!("Not queued again. The log has the error.")).into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::job_name;

    #[test]
    fn a_job_is_named_as_the_console_names_it() {
        assert_eq!(
            job_name(r#"{"display_name":"issues.send","job":"app::SendIssue"}"#).as_deref(),
            Some("issues.send")
        );
        assert_eq!(
            job_name(r#"{"job":"app::SendIssue"}"#).as_deref(),
            Some("app::SendIssue")
        );
        assert_eq!(job_name("not JSON"), None);
    }
}
