// The run claims each batch's token at its start, so that a batch that finishes before the run waits isn't lost.

use std::collections::BTreeMap;
use std::ops::Range;

use laravel::cache::{self, Lock};
use laravel::db::{self, Connection};
use laravel::queue::{self, BatchId};
use laravel::time::ToSpan;
use laravel::validation::InvalidInput;
use laravel::workflow::{self, Resumed, Run, RunId, Status, Workflow};
use serde_json::Value;

use super::{PROGRESS_LIFETIME, QueuedImport};
use crate::action::followed::{self, FollowedRun};
use crate::events::{ImportEnd, ImportEnded, dispatch_security};
use crate::export::owner_key;
use crate::hash::{cache_key, stored_name};
use crate::resource::BoxFuture;
use crate::resource::key_segment;
use crate::workplace::Workplace;
use crate::{ModelResource, Notification, PanelUser, schema};

/// How many of an import's chunks one batch runs. The run waits once for each batch, so that an
/// import of many chunks waits a few times rather than reading an inbox once for each chunk.
pub const BATCH_CHUNKS: u64 = 10;

/// How long the run waits for a batch's callback before it reads the batch itself, in minutes: a
/// callback that failed, or that came while the run had failed and lost its tokens, resumes nothing.
pub const BATCH_CHECK_MINUTES: i64 = 10;

// The labels of an import's run, by which a retry from the panel finds it, checks whose it is and follows it.
const IMPORT_ATTRIBUTE: &str = "import";
const ROWS_ATTRIBUTE: &str = "rows";

/// The label of an import's run that holds its [`unique_key`](QueuedImport::unique_key), by which an import or a retry
/// finds the user's run into the same list that goes on, and a retry checks that the run is the user's.
pub const LIST_ATTRIBUTE: &str = "list";

/// Whether the workflow run whose labels are `attributes`, as `laravel::workflow::runs` and
/// `laravel::workflow::find` give them, is a panel's import. Its retry is the import's **Try
/// again**, which checks whose import it is and that its files are kept, and a plugin that lists the
/// application's runs offers neither a retry nor a cancel of one.
pub fn is_run(attributes: &BTreeMap<String, String>) -> bool {
    [IMPORT_ATTRIBUTE, ROWS_ATTRIBUTE, LIST_ATTRIBUTE]
        .iter()
        .all(|label| attributes.contains_key(*label))
}

// How long a start or a retry holds its list, and waits for another one's.
const TURN_SECONDS: i64 = 5;

// The newest runs into a list among which one that goes on is looked for: one that was tried again may be older than the
// runs since.
const LIST_RUNS: usize = 1_000;

/// The table where each row of a queued import is recorded, by the import's `import_id` and the
/// row's `line` below the header from 0, in the transaction that writes the row. The host's
/// migration creates it:
///
/// ```ignore
/// tx.schema()
///     .create("imported_rows", |table| {
///         table.string("import_id").length(26);
///         table.big_integer("line");
///         table.primary(["import_id", "line"]);
///     })
///     .await
/// ```
pub const IMPORTED_ROWS_TABLE: &str = "imported_rows";

/// A row of a queued import, which its write records in [`IMPORTED_ROWS_TABLE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportedRow<'a> {
    /// The import's id.
    pub import: &'a str,
    /// The row's position below the file's header, from 0.
    pub line: u64,
}

/// How long a row of an import that resolves its record waits for another row of the same record,
/// and holds the record's lock at most.
pub(crate) const RECORD_LOCK_SECONDS: i64 = 60;

/// The lock of the record whose `column` holds `value` among the records of the resource at `slug`,
/// which a row of an import holds while it finds that record and updates or creates it: the rows of
/// chunks that run at once, and of imports that overlap, take turns, so that two rows of one record
/// create it once. Its name hashes the request's panel and tenant with the resource, the column and
/// the value, as the Go implementation's does. Take it before the row's transaction, which it outlives, since
/// a lock that a transaction on the cache's connection takes is invisible to other connections until
/// the commit.
///
/// # Errors
///
/// Fails when the cache's default store isn't defined.
pub fn record_lock(slug: &str, column: &str, value: &Value) -> laravel::Result<Lock> {
    let workplace = Workplace::current().key();
    let key = cache_key(
        "halogen.imports.record",
        &[&workplace, slug, column, &value.to_string()],
    );
    cache::lock(&key, RECORD_LOCK_SECONDS.seconds())
}

/// A resource whose imports run on a durable workflow, which `#[halogen::resource]` implements for
/// a resource with an import: its `{Resource}Import` workflow, which `halogen::testing` runs.
pub trait DurableImport: ModelResource {
    /// The workflow that runs the resource's imports.
    type Workflow: Workflow<Output = ()>;

    /// The run of `import` as `user`.
    fn workflow(user: Self::User, import: QueuedImport) -> Self::Workflow;
}

impl QueuedImport {
    /// The import's id, which names its files and its rows in [`IMPORTED_ROWS_TABLE`].
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The chunks of each batch, in order, at most [`BATCH_CHUNKS`] each.
    pub fn batches(&self) -> Vec<Range<u64>> {
        (0..self.chunks())
            .step_by(BATCH_CHUNKS as usize)
            .map(|start| start..(start + BATCH_CHUNKS).min(self.chunks()))
            .collect()
    }

    /// The token that the batch `batch` resumes once each of its jobs has run.
    pub fn batch_token(&self, batch: usize) -> String {
        format!("halogen.import.{}.batch.{batch}", self.id)
    }

    /// The tokens of the batches, which the run claims at its start.
    pub fn tokens(&self) -> Vec<String> {
        (0..self.batches().len()).map(|batch| self.batch_token(batch)).collect()
    }

    /// Labels `run` with the import's ID, its number of rows and its list, under its user, panel and tenant,
    /// by which "Try again" in the panel finds a run that failed, checks that it is the user's, and follows
    /// it again.
    pub fn set_run_attributes(&self, run: &Run) {
        run.set_attribute(IMPORT_ATTRIBUTE, self.id.as_str());
        run.set_attribute(ROWS_ATTRIBUTE, self.rows.to_string());
        run.set_attribute(LIST_ATTRIBUTE, self.unique_key());
    }

    /// Waits in `run` for the callback of the batch `batch`, queued as `id`, and reads the batch itself
    /// every [`BATCH_CHECK_MINUTES`] until the callback comes or the batch has finished or is gone.
    ///
    /// # Errors
    ///
    /// Fails when the run's store or the batches table can't be read.
    pub async fn wait_for_batch(&self, run: &Run, batch: usize, id: BatchId) -> laravel::Result<()> {
        let mut finished = run.inbox_for::<()>(self.batch_token(batch));
        let mut check = 0;
        while finished.next().timeout(BATCH_CHECK_MINUTES.minutes()).await?.is_none() {
            check += 1;
            let is_over = run
                .step(format!("check batch {batch} #{check}"), async move {
                    let found = queue::find_batch(id).await?;
                    laravel::Result::Ok(found.is_none_or(|batch| batch.is_finished()))
                })
                .await?;
            if is_over {
                break;
            }
        }
        Ok(())
    }

    /// Tells the run `run` that the batch `batch` has finished. A run that is gone or was cancelled
    /// leaves the import's files behind, which this deletes; a failed run keeps them for its retry.
    ///
    /// # Errors
    ///
    /// Fails when the run's store, the disk or the rows' table can't be reached.
    pub async fn finish_batch(&self, run: RunId, batch: usize) -> laravel::Result<()> {
        if workflow::resume(self.batch_token(batch), ()).await? == Resumed::NotFound && is_gone(run).await? {
            self.discard().await?;
        }
        Ok(())
    }

    /// Tells of the end of an import whose `run` was cancelled, once the batch that it stopped has
    /// finished: an [`ImportEnded`] event, with the rows written and refused by then, and the run's end
    /// on the user's pages.
    ///
    /// # Errors
    ///
    /// Fails when the run's store can't be read.
    pub async fn tell_cancelled<U: PanelUser>(&self, run: RunId) -> laravel::Result<()> {
        // A run cancelled as its batch finished tells of it both here and where it was cancelled.
        let told = format!("halogen.import-cancelled.{}", self.id);
        if is_cancelled(run).await? && cache::add(&told, true, PROGRESS_LIFETIME).await? {
            self.tell_end::<U>(ImportEnd::Cancelled).await;
            let panel = crate::panel::current::<U>().await?;
            // The user cancelled it, so the pages tell them and their notifications don't.
            let cancelled = Notification::new(panel.trans("imports.cancelled.title", &[]))
                .body(panel.trans("imports.cancelled.body", &[]))
                .status(schema::Status::Warning);
            let run = FollowedRun {
                is_cancelled: true,
                ..self.followed().await?
            };
            followed::end::<U>(run, cancelled.into()).await;
        }
        Ok(())
    }

    /// The import as the pages of the user who asked for it follow it, with the share of its rows read.
    ///
    /// # Errors
    ///
    /// Fails when the cache can't be read.
    pub async fn followed(&self) -> laravel::Result<FollowedRun> {
        Ok(FollowedRun {
            id: self.id.clone(),
            progress: Some(super::progress(&self.id, self.rows).await?),
            is_cancelled: false,
            owner: self.owner.clone(),
            workplace: self.workplace.clone(),
        })
    }

    // A chunk that has run left the file of its failures.
    async fn has_batch_in_flight(&self, run: RunId) -> laravel::Result<bool> {
        let Some(run) = workflow::find(run).await? else {
            return Ok(false);
        };
        let queued = run
            .steps()
            .iter()
            .filter(|step| step.name().starts_with("dispatch batch "))
            .count() as u64;
        let disk = self.disk()?;
        for chunk in 0..self.chunks().min(queued * BATCH_CHUNKS) {
            if disk.missing(&self.failures_path(chunk)).await? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    // The panel cancels an import by its ID, when no job may have it.
    pub(super) async fn remember(&self) -> laravel::Result<()> {
        cache::put(&kept_key(&self.id), self, PROGRESS_LIFETIME).await
    }

    // Its error is reported, so that the import's end goes on.
    pub(super) async fn tell_end<U: PanelUser>(&self, end: ImportEnd) {
        match self.ended::<U>(end).await {
            Ok(event) => dispatch_security(event).await,
            Err(error) => laravel::report(error),
        }
    }

    async fn ended<U: PanelUser>(&self, end: ImportEnd) -> laravel::Result<ImportEnded> {
        self.workplace.enter();
        let panel = crate::panel::current::<U>().await?;
        let written = self.connection()?.table(IMPORTED_ROWS_TABLE);
        let written = written
            .filter(db::col("import_id").eq(self.id.as_str()))
            .count()
            .await?;
        Ok(ImportEnded {
            panel: panel.path.to_string(),
            resource: self.place(),
            actor: self.owner_id(),
            end,
            written: written as u64,
            refused: self.refused().await?,
        })
    }

    fn connection(&self) -> laravel::Result<Connection> {
        match &self.connection {
            Some(name) => db::connection(name),
            None => db::default_connection(),
        }
    }

    /// The key that keeps one import of a user's into a resource, or into a manager's owner record,
    /// running at a time under one panel and tenant, `halogen.import.{user}/{panel}/{tenant}/{resource}`.
    /// One over 255 characters, which its column holds, is its first 190, a dot and its SHA-256.
    pub fn unique_key(&self) -> String {
        list_key(&self.owner, &self.workplace, &self.place())
    }

    /// Writes, as `user` in the run `run`, the chunks of `batch` whose jobs stopped before they
    /// finished, such as on a worker that stopped: each skips the rows that it wrote before.
    pub async fn complete<U: PanelUser>(&self, run: RunId, user: &U, batch: Range<u64>) -> laravel::Result<()> {
        let disk = self.disk()?;
        for chunk in batch {
            if disk.missing(&self.failures_path(chunk)).await? {
                self.run_chunk(run, user, chunk).await?;
            }
        }
        Ok(())
    }

    /// Runs the import as `user` in `run`: a batch for each [`BATCH_CHUNKS`] chunks of the file, which
    /// `dispatch` queues and the run waits for once, then the notification of how it went, which
    /// `notify` sends. The files stay until the user is told, so that a notification that fails sends
    /// again from them.
    ///
    /// # Errors
    ///
    /// Fails as a step of the run fails, which the run then tries again.
    pub async fn run<U: PanelUser>(
        &self,
        run: &Run,
        user: &U,
        dispatch: &(dyn Fn(Range<u64>, usize) -> BoxFuture<'static, BatchId> + Send + Sync),
        notify: &(dyn for<'n> Fn(&'n U, FollowedRun, Notification) -> BoxFuture<'n, ()> + Send + Sync),
    ) -> laravel::Result<()> {
        self.set_run_attributes(run);
        let batches = run.step("plan", async { Ok(self.batches()) }).await?;
        for (batch, chunks) in batches.into_iter().enumerate() {
            let queued = run
                .step(format!("dispatch batch {batch}"), dispatch(chunks.clone(), batch))
                .await?;
            self.wait_for_batch(run, batch, queued).await?;
            run.step(format!("complete batch {batch}"), self.complete(run.id(), user, chunks))
                .await?;
        }
        run.step("finish", async {
            let notification = self.finish(user).await?;
            let followed = FollowedRun {
                progress: Some(100),
                ..self.followed().await?
            };
            notify(user, followed, notification).await?;
            self.tell_end::<U>(ImportEnd::Finished).await;
            Ok(())
        })
        .await?;
        run.step("forget", self.discard()).await
    }

    /// Deletes the import's work files and the record of its rows, as a run that finished, that was
    /// cancelled or that another import of the user's stopped from starting leaves them.
    pub async fn discard(&self) -> laravel::Result<()> {
        self.workplace.enter();
        self.forget().await
    }

    /// The error of an import that another import of the user's into the same resource, still
    /// running, kept from starting, on the import's file.
    pub async fn already_running<U: PanelUser>() -> laravel::Result<laravel::Error> {
        let panel = crate::panel::current::<U>().await?;
        Ok(InvalidInput::new()
            .with("file", panel.trans("imports.file.running", &[]))
            .into())
    }

    // The rows' record goes first, since `halogen:prune` finds by its files the import that this leaves behind.
    pub(super) async fn forget(&self) -> laravel::Result<()> {
        self.connection()?
            .table(IMPORTED_ROWS_TABLE)
            .filter(db::col("import_id").eq(self.id.as_str()))
            .delete()
            .await?;
        cache::forget(&kept_key(&self.id)).await?;
        self.disk()?.delete_directory(&self.work_directory()).await
    }
}

fn kept_key(id: &str) -> String {
    format!("halogen.import.{id}")
}

/// Cancels the run `run` of the import `id`. A batch in flight tells of its end and deletes its files, once its jobs
/// have stopped.
pub(crate) async fn cancel<U: PanelUser>(id: &str, run: RunId) -> laravel::Result<()> {
    if !workflow::cancel(run).await? {
        return Ok(());
    }
    let Some(import) = cache::get::<QueuedImport>(&kept_key(id)).await? else {
        return Ok(());
    };
    if import.has_batch_in_flight(run).await? {
        return Ok(());
    }
    import.tell_cancelled::<U>(run).await?;
    import.discard().await
}

pub(super) async fn is_cancelled(run: RunId) -> laravel::Result<bool> {
    let run = workflow::find(run).await?;
    Ok(run.is_some_and(|run| run.status() == Status::Cancelled))
}

async fn is_gone(run: RunId) -> laravel::Result<bool> {
    let run = workflow::find(run).await?;
    Ok(run.is_none_or(|run| run.status() == Status::Cancelled))
}

pub(crate) fn list_key(owner: &str, workplace: &Workplace, place: &str) -> String {
    let user = key_segment(&owner_key(owner));
    stored_name(format!("halogen.import.{user}/{}/{place}", workplace.name()))
}

/// Runs `start` once no other import or retry is starting into `list`, with the user's run into it that goes on, if there
/// is one: the store gives a run's unique key up once it fails, and a retry doesn't take it again.
pub(crate) async fn in_turn<T, F, Fut>(list: &str, start: F) -> laravel::Result<T>
where
    F: FnOnce(Option<RunId>) -> Fut,
    Fut: Future<Output = laravel::Result<T>>,
{
    cache::lock(&cache_key("halogen.imports.turn", &[list]), TURN_SECONDS.seconds())?
        .block(TURN_SECONDS.seconds())
        .get(|| async move {
            let runs = workflow::runs()
                .attribute(LIST_ATTRIBUTE, list)
                .limit(LIST_RUNS)
                .await?;
            let going = runs.iter().find(|run| !run.status.has_ended()).map(|run| run.id);
            start(going).await
        })
        .await
}

/// The run of an import, as its labels find it.
pub(crate) struct ImportRun {
    pub(crate) id: RunId,
    pub(crate) status: Status,
    pub(crate) rows: u64,
    pub(crate) list: String,
}

pub(crate) async fn import_run(id: &str) -> laravel::Result<Option<ImportRun>> {
    let runs = workflow::runs().attribute(IMPORT_ATTRIBUTE, id).limit(1).await?;
    Ok(runs.into_iter().next().map(|mut run| ImportRun {
        id: run.id,
        status: run.status,
        rows: run
            .attributes
            .get(ROWS_ATTRIBUTE)
            .and_then(|rows| rows.parse().ok())
            .unwrap_or_default(),
        list: run.attributes.remove(LIST_ATTRIBUTE).unwrap_or_default(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relation_manager::Managed;

    fn import(rows: u64) -> QueuedImport {
        QueuedImport {
            id: "01JQ".into(),
            resource: "subscribers".into(),
            owner: "3331".into(),
            headers: Vec::new(),
            mapping: Vec::new(),
            rows,
            chunk_size: 100,
            disk: None,
            options: serde_json::Map::new(),
            workplace: Workplace::default(),
            manager: None,
            connection: None,
        }
    }

    #[test]
    fn a_run_is_an_imports_by_its_three_labels() {
        let labels = |names: &[&str]| -> BTreeMap<String, String> {
            names.iter().map(|name| (name.to_string(), "1".to_owned())).collect()
        };
        assert!(is_run(&labels(&["import", "rows", "list", "tenant"])));
        assert!(!is_run(&labels(&["import", "rows"])));
        assert!(!is_run(&labels(&["order"])));
    }

    #[test]
    fn the_chunks_run_in_batches_whose_tokens_the_run_waits_for() {
        assert_eq!(import(2_050).batches(), [0..10, 10..20, 20..21]);
        assert_eq!(import(250).batches().len(), 1);
        assert_eq!(
            import(1_000).tokens(),
            ["halogen.import.01JQ.batch.0"],
            "ten chunks are one batch"
        );
        // Queued outside a request, the import has no panel and no tenant.
        assert_eq!(import(250).unique_key(), "halogen.import.31///subscribers");
        let managed = QueuedImport {
            resource: "staff".into(),
            manager: Some(Managed::new("7", "posts")),
            ..import(250)
        };
        assert_eq!(managed.unique_key(), "halogen.import.31///staff/7/relations/posts");
        assert_eq!(managed.batch_name(), "halogen.import.staff.posts");
    }
}
