use halogen::action::{Actions, BulkActions, DeleteAction, DeleteBulkAction, ViewAction};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::Form;
use halogen::store::{Capability, RecordStore};
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Badge, Color, Icon};
use laravel::config::queue::{DatabaseFailedJobs, FailedJobs as Kept};
use laravel::db::{self, Builder, FromRow, col};
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;

use crate::{OperationsPolicy, OperationsUser, Placement};

/// A job that failed for good. Its payload stays out, since it may hold a reset link or a customer's
/// data.
#[derive(halogen::Row, Serialize, Clone)]
pub struct FailedJob {
    #[row(key)]
    pub job_id: String,
    pub job: String,
    pub connection: String,
    pub queue: String,
    pub error: String,
    pub failed_at: Timestamp,
    /// The command that queues the job again.
    pub retry: String,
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
            retry: format!("queue:retry {}", record.job_id),
            job_id: record.job_id,
            connection: record.connection,
            queue: record.queue,
            error: record.error,
            failed_at: record.failed_at,
        }
    }
}

// What `queue:failed` calls the job.
fn job_name(payload: &str) -> String {
    let payload: Value = serde_json::from_str(payload).unwrap_or_default();
    ["display_name", "job"]
        .iter()
        .find_map(|key| payload[*key].as_str())
        .unwrap_or("Unknown")
        .to_owned()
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
            Some(search) => {
                let pattern = format!("%{search}%");
                jobs.filter(col("queue").like(pattern.clone()) | col("error").like(pattern))
            }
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
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<FailedJob>> {
        let Some(jobs) = failed_jobs()? else {
            return Ok(None);
        };
        let record: Option<Record> = jobs.filter(col("job_id").eq(key)).first().await?;
        Ok(record.map(FailedJob::from))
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
    configuration = Placement,
    record_title_attribute = FailedJob::job,
    navigation_icon = Icon::CircleX,
    navigation_sort = 2,
    without_activity_log,
    without_create_page,
    without_edit_page
)]
impl<U: OperationsUser> halogen::StoreHooks for FailedJobResource<U> {
    fn form(form: Form<FailedJob>) -> Form<FailedJob> {
        form
    }

    fn table(table: Table<FailedJob>) -> Table<FailedJob> {
        table
            .columns((
                TextColumn::new(FailedJob::job),
                TextColumn::new(FailedJob::queue).badge().searchable(),
                TextColumn::new(FailedJob::connection),
                TextColumn::new(FailedJob::failed_at).label("Failed").since().sortable(),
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
            TextEntry::new(FailedJob::job),
            TextEntry::new(FailedJob::queue),
            TextEntry::new(FailedJob::connection),
            TextEntry::new(FailedJob::failed_at).label("Failed").date_time(),
            TextEntry::new(FailedJob::retry).label("Queue it again with").copyable(),
            TextEntry::new(FailedJob::error).column_span_full(),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<DeleteAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DeleteBulkAction>()
    }

    async fn navigation_badge(_user: &U) -> laravel::Result<Option<Badge>> {
        let Some(jobs) = failed_jobs()? else {
            return Ok(None);
        };
        let count = jobs.count().await?;
        Ok((count > 0).then(|| Badge::new(count).color(Color::Danger)))
    }
}

#[cfg(test)]
mod tests {
    use super::job_name;

    #[test]
    fn a_job_is_named_as_the_console_names_it() {
        assert_eq!(
            job_name(r#"{"display_name":"issues.send","job":"app::SendIssue"}"#),
            "issues.send"
        );
        assert_eq!(job_name(r#"{"job":"app::SendIssue"}"#), "app::SendIssue");
        assert_eq!(job_name("not JSON"), "Unknown");
    }
}
