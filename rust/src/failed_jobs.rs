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

use crate::{OperationsPolicy, OperationsText, OperationsUser, Placement};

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
    configuration = Placement,
    model_label = OperationsText::FailedJobsModel,
    plural_model_label = OperationsText::FailedJobsModels,
    navigation_label = OperationsText::FailedJobsNavigation,
    record_title_attribute = FailedJob::job,
    navigation_icon = Icon::CircleX,
    navigation_sort = 2,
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
                TextColumn::new(FailedJob::job)
                    .label(OperationsText::FailedJobsJob)
                    .placeholder(OperationsText::FailedJobsUnknown),
                TextColumn::new(FailedJob::queue)
                    .label(OperationsText::FailedJobsQueue)
                    .badge()
                    .searchable(),
                TextColumn::new(FailedJob::connection).label(OperationsText::FailedJobsConnection),
                TextColumn::new(FailedJob::failed_at)
                    .label(OperationsText::FailedJobsFailedAt)
                    .since()
                    .date_time_tooltip()
                    .sortable(),
            ))
            .default_sort(FailedJob::failed_at, SortDirection::Desc)
            .search_placeholder(OperationsText::FailedJobsSearch)
            .empty_state_heading(OperationsText::FailedJobsEmptyHeading)
            .empty_state_description(OperationsText::FailedJobsEmptyDescription)
            .empty_state_icon(Icon::CircleCheck)
            .paginated([25, 50, 100])
    }

    fn infolist(infolist: Infolist<FailedJob>) -> Infolist<FailedJob> {
        infolist.components((
            TextEntry::new(FailedJob::job)
                .label(OperationsText::FailedJobsJob)
                .placeholder(OperationsText::FailedJobsUnknown),
            TextEntry::new(FailedJob::queue).label(OperationsText::FailedJobsQueue),
            TextEntry::new(FailedJob::connection).label(OperationsText::FailedJobsConnection),
            TextEntry::new(FailedJob::failed_at)
                .label(OperationsText::FailedJobsFailedAt)
                .date_time(),
            TextEntry::new(FailedJob::retry)
                .label(OperationsText::FailedJobsCommand)
                .copyable(),
            TextEntry::new(FailedJob::error)
                .label(OperationsText::FailedJobsError)
                .column_span_full(),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<DeleteAction>()
    }

    // After an outage, hundreds of jobs fail at once, and those that aren't worth running again go together.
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
