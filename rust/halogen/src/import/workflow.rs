//! An import's durable workflow, which `#[halogen::resource]` generates for each resource with an
//! import, as the `{Resource}Import` workflow beside it:
//!
//! 1. `plan`: the import's chunks, in batches of at most [`BATCH_CHUNKS`];
//! 2. for each batch, `dispatch batch {n}` queues a job for each of its chunks, whose batch's
//!    `finally` callback resumes the run's token for the batch, which the run waits for once, and
//!    `complete batch {n}` then writes, in the run, any chunk whose job stopped before it finished;
//! 3. `finish` writes the file of the failed rows and notifies the user who asked for the import;
//! 4. `forget` deletes the import's work files and the record of its rows.
//!
//! A relation manager's import runs the same workflow, which its manager generates, and binds the
//! manager to its owner record again in each job, as the owner's edit page does.
//!
//! The run starts unique to its user and resource, and claims each batch's token at its start so
//! that a batch that finishes before the run waits isn't lost. A run that fails notifies the user
//! and keeps its input, its files and the record of its rows, which `halogen:prune` deletes past
//! the panel's `exports_retention`.
//! A worker that stops mid-run leaves the run where it was: the next advance replays the recorded
//! steps and goes on from the pending batch, and a chunk that runs again skips the rows that it
//! wrote, which [`IMPORTED_ROWS_TABLE`] records with each write. `laravel workflow:cancel {id}`
//! stops the run and its jobs, and `laravel workflow:retry {id}` resumes a failed run from the step
//! that failed.

use std::ops::Range;

use laravel::cache::{self, Lock};
use laravel::db;
use laravel::time::ToSpan;
use laravel::validation::InvalidInput;
use laravel::workflow::{self, RunId, Status, Workflow};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::QueuedImport;
use crate::ModelResource;
use crate::http::PanelUser;

/// How many of an import's chunks one batch runs. The run waits once for each batch, so that an
/// import of many chunks waits a few times rather than reading an inbox once for each chunk.
pub const BATCH_CHUNKS: u64 = 10;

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
pub const RECORD_LOCK_SECONDS: i64 = 60;

/// The lock of the record whose `column` holds `value` among the records of the resource at `slug`,
/// which a row of an import holds while it finds that record and updates or creates it: the rows of
/// chunks that run at once, and of imports that overlap, take turns, so that two rows of one record
/// create it once. Its name hashes the request's panel and tenant with the resource, the column and
/// the value, as the Go edition's does. Take it before the row's transaction, which it outlives, since
/// a lock that a transaction on the cache's connection takes is invisible to other connections until
/// the commit.
///
/// # Errors
///
/// Fails when the cache's default store isn't defined.
pub fn record_lock(slug: &str, column: &str, value: &Value) -> laravel::Result<Lock> {
    let workplace = crate::workplace::Workplace::current().key();
    let identity = Sha256::digest(format!("{workplace}\0{slug}\0{column}\0{value}"));
    cache::lock(
        &format!("halogen.imports.record:{}", hex::encode(identity)),
        RECORD_LOCK_SECONDS.seconds(),
    )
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

    /// The key that keeps one import of a user's into a resource, or into a manager's owner record,
    /// running at a time, `halogen.import.{user}.{resource}`.
    pub fn unique_key(&self) -> String {
        format!("halogen.import.{}.{}", self.owner, self.place())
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

    /// Deletes the import's files and the record of its rows.
    pub(super) async fn forget(&self) -> laravel::Result<()> {
        self.disk()?.delete_directory(&self.work_directory()).await?;
        let connection = match &self.connection {
            Some(name) => db::connection(name)?,
            None => db::default_connection()?,
        };
        connection
            .table(IMPORTED_ROWS_TABLE)
            .filter(db::col("import_id").eq(self.id.as_str()))
            .delete()
            .await?;
        Ok(())
    }
}

/// Whether the run `run` was cancelled, so that its jobs write no more rows.
pub(super) async fn is_cancelled(run: RunId) -> laravel::Result<bool> {
    let run = workflow::find(run).await?;
    Ok(run.is_some_and(|run| run.status() == Status::Cancelled))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relation_manager::Managed;

    fn import(rows: u64) -> QueuedImport {
        QueuedImport {
            id: "01JQ".into(),
            resource: "subscribers".into(),
            owner: "31".into(),
            headers: Vec::new(),
            mapping: Vec::new(),
            rows,
            chunk_size: 100,
            disk: None,
            workplace: crate::workplace::Workplace::default(),
            manager: None,
            connection: None,
        }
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
        assert_eq!(import(250).unique_key(), "halogen.import.31.subscribers");
        let managed = QueuedImport {
            resource: "staff".into(),
            manager: Some(Managed::new("7", "posts")),
            ..import(250)
        };
        assert_eq!(managed.unique_key(), "halogen.import.31.staff/7/relations/posts");
        assert_eq!(managed.batch_name(), "halogen.import.staff.posts");
    }
}
