//! An export that a queue batch writes on ranges of its records: a job for each range of the list's
//! order, then a callback that puts the file together and notifies the user who asked for it.
//!
//! The request queues a job that plans the export, away from the request's time limit, since it
//! reads the key of every record that the list holds: one query reads them, in the list's order,
//! and the plan writes them to the export's files disk, [`RANGE_ROWS`] to a range, then queues the
//! batch. That freezes the export's records: each job reads the records of its own range's keys, a
//! page at a time, and writes them in the order that the plan read. A record that the list held at
//! the start lands in one range alone, so the file holds it once, however its values move it in the
//! list's order while the jobs run, and a record added since waits for the next export. A record
//! deleted since, or one that the user's query scope or the export's filters no longer let in, is
//! left out. The plan runs for at most [`PLAN_TIMEOUT`], and when it fails, as when it runs out of
//! time, the files disk can't be written or the user may no longer export the list, it tells the user
//! that the export failed and deletes the ranges that it wrote.
//!
//! Each job appends its rows to a part of the file on the export's files disk, as a JSON line of
//! cells for each row, and the callback writes the file from the parts as a stream, through its
//! [`ExportFormat`](super::ExportFormat): a CSV file is the header and the rows one after the other,
//! and a workbook takes the rows one at a time through `rust_xlsxwriter`'s constant memory mode.
//! Neither holds the rows in memory. Once every job has run, whether the batch finished, failed or
//! timed out, the parts are deleted.
//!
//! A `Queueable` can't be generic, so `#[halogen::resource]` and `#[halogen::relation_manager]`
//! generate the plan, the batch's job and its callback for each resource and manager in the host
//! crate. The plan and each job check the panel's access rule and the policy's `export` ability again
//! before they read a record, and a relation manager's bind the manager to its owner again, as the
//! owner's edit page does. The file sits in a directory of its user's own for the panel, the tenant
//! and the resource it came from, or the manager and its owner record, which only their download
//! through that resource or manager, in that panel and under that tenant, reaches: the notification
//! that links to it is theirs alone, a user who may no longer list the resource's records can't reach
//! it through another resource's URL, and one who left the tenant can't reach it under another that
//! they still belong to.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use laravel::auth::Authenticatable;
use laravel::storage::{Bytes, Disk};
use laravel::stream::{BoxStream, Stream, TryStreamExt, try_stream};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{ExportAction, ExportRequest, ExportedColumn, Sheet};
use crate::form::disk;
use crate::http::PanelUser;
use crate::relation_manager::{Managed, reach};
use crate::schema::Status;
use crate::workplace::Workplace;
use crate::{Notification, NotificationAction};

/// The directory of a files disk that holds the users' exported files and the failed rows of their
/// imports, one directory for each user and resource.
pub(crate) const DIRECTORY: &str = "halogen-files";

/// How many records each job of a queued export writes, at most, as its plan splits the list.
pub const RANGE_ROWS: u64 = 10_000;

/// How long the job that plans a queued export may run, past the queue's default of a minute, since
/// it reads the key of every record that the list holds and writes them to the files disk. A worker
/// cancels a plan that runs out, and the user who asked for the export is told that it failed.
pub const PLAN_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/// The queued work of a resource's export: the job that plans it, which freezes the keys of its
/// records and queues its batch, then the batch's job for each range of its list's order, and the
/// callback that writes the file, notifies its user and deletes the jobs' parts. `#[halogen::resource]`
/// implements it for a resource with `export`, and `halogen::testing` runs them one at a time
/// ([`AssertsQueuedExports::queued_export_plan`](crate::testing::AssertsQueuedExports::queued_export_plan) and
/// [`AssertsQueuedExports::queued_export`](crate::testing::AssertsQueuedExports::queued_export)).
pub trait ExportJobs {
    /// The job that plans the export.
    type Plan: laravel::queue::Job + Clone;
    /// A job of the batch.
    type Chunk: laravel::queue::Job + Clone;
    /// The batch's callback, for its `then`, `catch` and `finally`.
    type Finished: laravel::queue::Callback + Clone;
}

/// An export on its way through a queue batch, which its jobs and its callback carry:
/// `#[halogen::resource]` dispatches it through
/// [`ResourceExports::queue_export`](crate::ResourceExports::queue_export).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueuedExport {
    id: String,
    resource: String,
    owner: String,
    request: ExportRequest,
    columns: Vec<ExportedColumn>,
    /// The ID of the export's format, which the callback finds among the action's formats.
    format: String,
    /// How many ranges the plan froze the records in, one for each job.
    ranges: u64,
    /// The disk that holds the parts and the file, or the default disk.
    disk: Option<String>,
    /// The panel and the tenant of the request that asked for the export, which its jobs and its
    /// callback enter.
    #[serde(default)]
    workplace: Workplace,
    /// The relation manager whose records it exports, of a record of `resource`, for a manager's.
    #[serde(default)]
    manager: Option<Managed>,
}

impl QueuedExport {
    pub(crate) fn new<U: Authenticatable>(
        resource: &str,
        user: &U,
        request: ExportRequest,
        columns: Vec<ExportedColumn>,
        format: &str,
        disk: Option<String>,
        manager: Option<Managed>,
    ) -> Self {
        Self {
            id: laravel::str::ulid().to_string(),
            resource: resource.to_owned(),
            owner: owner(user),
            request,
            columns,
            format: format.to_owned(),
            ranges: 0,
            disk,
            workplace: Workplace::current(),
            manager,
        }
    }

    /// The export's ID, a ULID, which names its file.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The directory of the export's files: its user's under the panel and the tenant that they asked in.
    fn directory(&self) -> String {
        workplace_owner(&self.owner, &self.workplace)
    }

    /// What the export's files are kept and reached under: the resource's slug, or a relation
    /// manager's path under its owner record.
    fn place(&self) -> String {
        place(&self.resource, self.manager.as_ref())
    }

    /// Plans the export as `user`, the job that [`ResourceExports::queue_export`] queues: enters the
    /// panel and the tenant of the request that asked for it, reaches its resource, or its relation
    /// manager bound to the owner again, and freezes its records and dispatches its batch there.
    ///
    /// [`ResourceExports::queue_export`]: crate::ResourceExports::queue_export
    pub async fn plan<U: PanelUser>(self, user: &U) -> laravel::Result<()> {
        let panel = self.workplace.authorize(user).await?;
        let resource = reach(&panel, user, &self.resource, self.manager.as_ref()).await?;
        let exports = resource.exports().ok_or_else(|| laravel::abort(404))?;
        exports.queue_export_batch(user, self).await
    }

    /// Writes the part of the job `chunk` as `user`, as [`plan`](Self::plan) reaches the export's
    /// resource or relation manager.
    pub async fn write_chunk<U: PanelUser>(&self, user: &U, chunk: u64) -> laravel::Result<()> {
        let panel = self.workplace.authorize(user).await?;
        let resource = reach(&panel, user, &self.resource, self.manager.as_ref()).await?;
        let exports = resource.exports().ok_or_else(|| laravel::abort(404))?;
        exports.export_chunk(user, self, chunk).await
    }

    /// What the user asked of the export: the list's query, whose search, filters, tab and sort
    /// select the records, and the selection's keys, if any.
    pub fn request(&self) -> &ExportRequest {
        &self.request
    }

    /// The columns of `sheet`, the columns that the user sees now, that the file has. Fails with a
    /// `403` when the sheet lacks one, as when their role changed since they asked for the export.
    pub fn sheet<M: 'static>(&self, sheet: Sheet<M>) -> laravel::Result<Sheet<M>> {
        let names: Vec<String> = self.columns.iter().map(|column| column.name.clone()).collect();
        sheet.select(Some(&names)).map_err(|_| changed_columns())
    }

    /// The export with its records frozen: `keys`, the keys of the records in the list's order,
    /// written to the export's files disk [`RANGE_ROWS`] to a range. A list without records has one
    /// range, which holds none.
    ///
    /// # Errors
    ///
    /// Fails when a key can't be read or a range can't be written.
    pub async fn freeze<K: Serialize>(self, mut keys: BoxStream<'_, laravel::Result<K>>) -> laravel::Result<Self> {
        let disk = self.disk()?;
        let mut ranges = 0;
        let mut range = Vec::new();
        while let Some(key) = keys.try_next().await? {
            range.push(key);
            if range.len() as u64 == RANGE_ROWS {
                disk.put(&self.keys_path(ranges), serde_json::to_vec(&range)?).await?;
                range.clear();
                ranges += 1;
            }
        }
        if !range.is_empty() || ranges == 0 {
            disk.put(&self.keys_path(ranges), serde_json::to_vec(&range)?).await?;
            ranges += 1;
        }
        Ok(Self { ranges, ..self })
    }

    /// How many jobs write the rows: one for each range.
    pub fn chunks(&self) -> u64 {
        self.ranges
    }

    /// The keys of the records of the job `chunk`'s range, in the list's order, as the plan froze
    /// them.
    ///
    /// # Errors
    ///
    /// Fails when the range can't be read.
    pub async fn keys<K: DeserializeOwned>(&self, chunk: u64) -> laravel::Result<Vec<K>> {
        self.disk()?.json(&self.keys_path(chunk)).await
    }

    /// The name of the batch, `halogen.export.{resource}`, or `halogen.export.{resource}.{relation}`
    /// for a relation manager's, which `halogen::testing` asserts on.
    pub fn batch_name(&self) -> String {
        match &self.manager {
            Some(manager) => format!("halogen.export.{}.{}", self.resource, manager.relation),
            None => format!("halogen.export.{}", self.resource),
        }
    }

    /// Writes the part of the job `chunk`: the rows of the records of `pages`, as they come. `record`
    /// gives each record's JSON with the values of its relation columns. Fails when `sheet`, the
    /// columns that the user sees now, isn't what they saw when they asked for the export, as when
    /// their role changed since: the file would mix two sets of columns.
    pub async fn write_part<M, F>(
        &self,
        chunk: u64,
        sheet: Sheet<M>,
        mut pages: BoxStream<'static, laravel::Result<Vec<M>>>,
        record: F,
    ) -> laravel::Result<()>
    where
        M: Send + Sync + 'static,
        F: Fn(&M) -> laravel::Result<Value> + Send + 'static,
    {
        if sheet.exported_columns() != self.columns {
            return Err(changed_columns());
        }
        let written = Arc::new(AtomicU64::new(0));
        let count = Arc::clone(&written);
        let part: BoxStream<'static, laravel::Result<Bytes>> = Box::pin(try_stream! {
            while let Some(page) = pages.try_next().await? {
                let mut lines = String::new();
                for model in &page {
                    lines.push_str(&serde_json::to_string(&sheet.cells(model, &record(model)?))?);
                    lines.push('\n');
                }
                count.fetch_add(page.len() as u64, Ordering::Relaxed);
                yield Bytes::from(lines);
            }
        });
        let disk = self.disk()?;
        disk.write_stream(&self.part_path(chunk), part).await?;
        disk.put(&self.rows_path(chunk), written.load(Ordering::Relaxed).to_string())
            .await
    }

    /// Writes the file from the jobs' parts in its format, which `action`, the resource's export,
    /// offers, and returns the notification that links the user who asked for the export to the file,
    /// under the panel and the tenant that they asked in. Fails when the action no longer offers the
    /// format.
    pub async fn finish<U: PanelUser, M: Send + Sync + 'static>(
        &self,
        action: &ExportAction<M>,
    ) -> laravel::Result<Notification> {
        self.workplace.enter();
        let panel = crate::panel::current::<U>().await?;
        let disk = self.disk()?;
        let mut written = 0;
        for chunk in 0..self.chunks() {
            let rows = disk.get(&self.rows_path(chunk)).await?;
            written += String::from_utf8_lossy(&rows)
                .trim()
                .parse::<usize>()
                .unwrap_or_default();
        }
        let format = action
            .format(&self.format)
            .ok_or_else(|| laravel::Error::msg(format!("the export no longer offers the format `{}`", self.format)))?;
        let name = format!("{}.{}", self.id, format.extension());
        let path = file_path(&self.directory(), &self.place(), &name);
        let rows = self.rows(disk.clone());
        disk.write_stream(&path, format.write(self.columns.clone(), Box::pin(rows)))
            .await?;
        let url = panel.url(&format!("/{}/exports/{name}", self.place()));
        // A new tab, since the panel's own links are Inertia visits, which can't save a file.
        Ok(Notification::new(panel.trans("exports.completed.title", &[]))
            .body(panel.trans_choice("exports.completed.body", written))
            .status(Status::Success)
            .actions([NotificationAction::new(panel.trans("exports.completed.download", &[]))
                .url(url)
                .open_url_in_new_tab()
                .mark_as_read()]))
    }

    /// The notification that tells the user who asked for the export that it failed.
    pub async fn fail<U: PanelUser>(&self) -> laravel::Result<Notification> {
        self.workplace.enter();
        let panel = crate::panel::current::<U>().await?;
        Ok(Notification::new(panel.trans("exports.failed.title", &[]))
            .body(panel.trans("exports.failed.body", &[]))
            .status(Status::Danger))
    }

    /// Deletes the jobs' parts, once every job has run, whether the export finished or not.
    pub async fn clean_up(&self) -> laravel::Result<()> {
        self.disk()?
            .delete_directory(&work_directory(&self.directory(), &self.place(), &self.id))
            .await
    }

    /// The rows of the parts, as their jobs wrote them, each a JSON line of cells.
    fn rows(&self, disk: Disk) -> impl Stream<Item = laravel::Result<Vec<Value>>> + Send + 'static {
        let parts: Vec<String> = (0..self.chunks()).map(|chunk| self.part_path(chunk)).collect();
        try_stream! {
            for path in parts {
                let mut part = disk.read_stream(&path).await?.stream;
                let mut pending = Vec::new();
                while let Some(bytes) = part.try_next().await? {
                    pending.extend_from_slice(&bytes);
                    while let Some(end) = pending.iter().position(|byte| *byte == b'\n') {
                        let line: Vec<u8> = pending.drain(..=end).collect();
                        yield serde_json::from_slice::<Vec<Value>>(&line[..end])?;
                    }
                }
            }
        }
    }

    fn disk(&self) -> laravel::Result<Disk> {
        disk(self.disk.as_deref())
    }

    fn keys_path(&self, chunk: u64) -> String {
        format!(
            "{}/{chunk:06}.keys",
            work_directory(&self.directory(), &self.place(), &self.id)
        )
    }

    fn part_path(&self, chunk: u64) -> String {
        format!(
            "{}/{chunk:06}.part",
            work_directory(&self.directory(), &self.place(), &self.id)
        )
    }

    fn rows_path(&self, chunk: u64) -> String {
        format!(
            "{}/{chunk:06}.rows",
            work_directory(&self.directory(), &self.place(), &self.id)
        )
    }
}

/// The error of a job whose user sees other columns than when they asked for the export.
fn changed_columns() -> laravel::Error {
    laravel::abort_with(403, "the columns that the user may see changed during the export")
}

/// The directory of `user`'s files: their key, as the session stores it, in hex, which keeps any key
/// one path segment.
pub(crate) fn owner<U: Authenticatable>(user: &U) -> String {
    hex(&serde_json::to_string(&user.auth_id()).unwrap_or_default())
}

/// The directory of the files that `owner` exports or imports in `workplace`, the panel and the
/// tenant of the request that asks: their own directory, then one of the panel's URL and the tenant's
/// key, so that a download through another panel or under another tenant, which the user may still
/// reach, finds nothing.
pub(crate) fn workplace_owner(owner: &str, workplace: &Workplace) -> String {
    format!("{owner}/{}", hex(&workplace.key()))
}

/// What the files that a user exports or imports through the resource `resource` are kept under:
/// its slug, or through its relation manager `manager`, the manager's path under its owner record, so
/// that a download through another owner's manager finds nothing.
pub(crate) fn place(resource: &str, manager: Option<&Managed>) -> String {
    match manager {
        Some(manager) => manager.path(resource),
        None => resource.to_owned(),
    }
}

/// The path of the file `name` that `owner` exported or imported through the resource `resource`, on
/// its files disk. The resource's own directory keeps a download through another resource's URL,
/// whose records the user may still list, from reaching it.
pub(crate) fn file_path(owner: &str, resource: &str, name: &str) -> String {
    format!("{DIRECTORY}/{owner}/{}/{name}", hex(resource))
}

/// The directory of the files disk where the jobs of `owner`'s export or import `id` through the
/// resource `resource` keep their parts or rows until its callback writes the file.
pub(crate) fn work_directory(owner: &str, resource: &str, id: &str) -> String {
    file_path(owner, resource, id)
}

/// `text` in hex, which keeps any text one path segment.
fn hex(text: &str) -> String {
    text.bytes().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_batch_is_named_after_the_resource() {
        let export = QueuedExport {
            id: "01J".into(),
            resource: "posts".into(),
            owner: "3432".into(),
            request: ExportRequest::default(),
            columns: Vec::new(),
            format: "csv".to_owned(),
            ranges: 3,
            disk: None,
            workplace: Workplace::default(),
            manager: None,
        };
        assert_eq!(export.chunks(), 3);
        assert_eq!(export.batch_name(), "halogen.export.posts");
        // Queued outside a request, the export's place among the panels and tenants is empty, in hex `20`.
        assert_eq!(export.keys_path(2), "halogen-files/3432/20/706f737473/01J/000002.keys");
        let managed = QueuedExport {
            resource: "staff".into(),
            manager: Some(Managed::new("7", "posts")),
            ..export
        };
        assert_eq!(managed.batch_name(), "halogen.export.staff.posts");
        assert_eq!(managed.place(), "staff/7/relations/posts");
        assert_ne!(
            managed.keys_path(2),
            QueuedExport {
                manager: Some(Managed::new("8", "posts")),
                ..managed.clone()
            }
            .keys_path(2),
            "another owner's export keeps its own files"
        );
    }

    #[test]
    fn a_users_files_sit_in_a_directory_of_their_key() {
        #[derive(Clone)]
        struct User(String);
        impl Authenticatable for User {
            type Id = String;
            fn auth_id(&self) -> String {
                self.0.clone()
            }
            fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
                None
            }
            fn remember_token(&self) -> Option<&str> {
                None
            }
        }
        assert_eq!(owner(&User("a/b".into())), "22612f6222");
        assert_eq!(file_path("2a", "posts", "x.csv"), "halogen-files/2a/706f737473/x.csv");
        assert_ne!(
            file_path("2a", "posts", "x.csv"),
            file_path("2a", "subscribers", "x.csv"),
            "a file is reached through the resource it came from alone"
        );
    }
}
