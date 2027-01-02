// A record that the list held at the start lands in one range alone, so the file holds it once however its values move
// it while the jobs run. A `Queueable` can't be generic, so the macros generate the jobs in the host crate.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use laravel::auth::Authenticatable;
use laravel::queue::BatchId;
use laravel::storage::{Bytes, Disk};
use laravel::stream::{BoxStream, Stream, TryStreamExt, try_stream};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{ExportRequest, ExportSpec, ExportedColumn, Sheet};
use crate::action::followed::{self, FollowedRun, State};
use crate::activity_log::key_text;
use crate::form::disk;
use crate::hash::stored_name;
use crate::page::parse_record_page_path;
use crate::relation_manager::{Managed, reach};
use crate::resource::ErasedRecord;
use crate::resource::engine::records::Records;
use crate::schema::{BuiltinActionName, Status};
use crate::workplace::Workplace;
use crate::{Notification, NotificationAction, PanelUser};

pub(crate) const DIRECTORY: &str = "halogen-files";

/// How many records each job of a queued export writes, at most, as its plan splits the list.
pub const RANGE_ROWS: u64 = 10_000;

/// How long the job that plans a queued export may run, past the queue's default of a minute, since
/// it reads the key of every record that the list holds and writes them to the files disk. A worker
/// cancels a plan that runs out, and the user who asked for the export is told that it failed.
pub const PLAN_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/// How long the job of a range may run.
pub const CHUNK_TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// The queued work of a resource's export: the job that plans it, which freezes the keys of its
/// records and queues its batch, then the batch's job for each range of its list's order, and the
/// callback that queues the last job, which writes the file, notifies its user and deletes the jobs'
/// parts. The queue tries each of the jobs again. `#[halogen::resource]` implements it for a resource
/// with `export`, and `halogen::testing` runs them one at a time
/// ([`AssertsQueuedExports`](crate::testing::AssertsQueuedExports)).
pub trait ExportJobs {
    /// The job that plans the export.
    type Plan: laravel::queue::Job + Clone;
    /// A job of the batch.
    type Chunk: laravel::queue::Job + Clone;
    /// The batch's callback, for its `then` and `catch`, which queues the last job.
    type Finished: laravel::queue::Callback + Clone;
    /// The last job, which tells the user.
    type Finish: laravel::queue::Job + Clone;
}

/// An export on its way through a queue batch, which its jobs and its callback carry:
/// `#[halogen::resource]` dispatches it through
/// [`ResourceExports::queue_export`](crate::resource::ResourceExports::queue_export).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueuedExport {
    id: String,
    resource: String,
    owner: String,
    request: ExportRequest,
    columns: Vec<ExportedColumn>,
    format: String,
    ranges: u64,
    disk: Option<String>,
    #[serde(default)]
    workplace: Workplace,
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

    /// The export as the pages of the user who asked for it follow it.
    pub fn followed(&self) -> FollowedRun {
        FollowedRun {
            id: self.id.clone(),
            progress: None,
            is_cancelled: false,
            owner: self.owner.clone(),
            workplace: self.workplace.clone(),
        }
    }

    /// Has the pages of the user who asked for the export follow `batch`, which writes its rows. The
    /// jobs go on without it, so an error is only reported.
    pub async fn follow_batch<U: PanelUser>(&self, batch: BatchId) {
        if let Err(error) = followed::enter::<U>(&self.followed(), State::Export { batch }).await {
            laravel::report(error);
        }
    }

    /// Whether an earlier try told the user how the export went.
    ///
    /// # Errors
    ///
    /// Fails when the cache can't be read.
    pub async fn is_told(&self) -> laravel::Result<bool> {
        followed::is_told(&self.id).await
    }

    fn directory(&self) -> String {
        workplace_owner(&self.owner, &self.workplace)
    }

    fn place(&self) -> String {
        place(&self.resource, self.manager.as_ref())
    }

    /// Plans the export as `user`, the job that [`ResourceExports::queue_export`] queues: enters the
    /// panel and the tenant of the request that asked for it, reaches its resource, or its relation
    /// manager bound to the owner again, and freezes its records and dispatches its batch there.
    ///
    /// [`ResourceExports::queue_export`]: crate::resource::ResourceExports::queue_export
    pub async fn plan<U: PanelUser>(self, user: &U) -> laravel::Result<()> {
        let panel = self.workplace.authorize(user).await?;
        followed::begin(&panel, &self.followed()).await;
        // An earlier try queued the batch.
        if followed::is_batched::<U>(&self.followed()).await? {
            return Ok(());
        }
        let resource = reach(
            &panel,
            user,
            &self.resource,
            self.manager.as_ref(),
            BuiltinActionName::Export.as_str(),
        )
        .await?;
        let exports = resource.exports().ok_or_else(|| laravel::abort(404))?;
        exports.queue_export_batch(user, self).await
    }

    /// Writes the part of the job `chunk` as `user`, as [`plan`](Self::plan) reaches the export's
    /// resource or relation manager.
    pub async fn write_chunk<U: PanelUser>(&self, user: &U, chunk: u64) -> laravel::Result<()> {
        let panel = self.workplace.authorize(user).await?;
        let resource = reach(
            &panel,
            user,
            &self.resource,
            self.manager.as_ref(),
            BuiltinActionName::Export.as_str(),
        )
        .await?;
        let exports = resource.exports().ok_or_else(|| laravel::abort(404))?;
        exports.export_chunk(user, self, chunk).await
    }

    /// What the user asked of the export: the list's query, whose search, filters, tab and sort
    /// select the records, and the selection's keys, if any.
    pub(crate) fn request(&self) -> &ExportRequest {
        &self.request
    }

    /// The columns of `sheet`, the columns that the user sees now, that the file has. Fails with a
    /// `403` when the sheet lacks one, as when their role changed since they asked for the export.
    pub fn sheet(&self, sheet: Sheet) -> laravel::Result<Sheet> {
        let names: Vec<String> = self.columns.iter().map(|column| column.name.clone()).collect();
        sheet.select(Some(&names)).map_err(|_| changed_columns())
    }

    // The export with its records frozen: `keys`, the keys of the records in the list's order, written to the export's
    // files disk `RANGE_ROWS` to a range. A list without records has one range, which holds none.
    pub(crate) async fn freeze(self, mut keys: BoxStream<'_, laravel::Result<Value>>) -> laravel::Result<Self> {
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

    // The keys of the records of the job `chunk`'s range, in the list's order, as the plan froze them.
    pub(crate) async fn keys(&self, chunk: u64) -> laravel::Result<Vec<Value>> {
        self.disk()?.json(&self.keys_path(chunk)).await
    }

    /// The name of the batch, `halogen.export.{resource}`, or `halogen.export.{resource}.{relation}`
    /// for a relation manager's, which `halogen::testing` asserts on. A nested resource's `{resource}`
    /// is `{parent}/{slug}`.
    pub fn batch_name(&self) -> String {
        batch_name("export", &self.resource, self.manager.as_ref(), None)
    }

    // Writes the part of the job `chunk`: the rows of the records of `pages`, as they come. `attributes` gives each
    // record's JSON with the values of its relation columns. Fails when `sheet`, the columns that the user sees now,
    // isn't what they saw when they asked for the export, as when their role changed since: the file would mix two sets
    // of columns.
    pub(crate) async fn write_part(
        &self,
        chunk: u64,
        sheet: Sheet,
        mut pages: BoxStream<'static, laravel::Result<Records>>,
        attributes: impl Fn(&ErasedRecord<'_>) -> laravel::Result<Value> + Send + 'static,
    ) -> laravel::Result<()> {
        if sheet.exported_columns() != self.columns {
            return Err(changed_columns());
        }
        let written = Arc::new(AtomicU64::new(0));
        let count = Arc::clone(&written);
        let resource = self.resource.clone();
        let part: BoxStream<'static, laravel::Result<Bytes>> = Box::pin(try_stream! {
            while let Some(page) = pages.try_next().await? {
                let mut lines = String::new();
                for record in page.iter(&resource) {
                    let cells = sheet.cells(&record, &attributes(&record)?);
                    lines.push_str(&serde_json::to_string(&cells)?);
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
    pub async fn finish<U: PanelUser>(&self, action: &ExportSpec) -> laravel::Result<Notification> {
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

    /// Deletes the jobs' parts, once the user is told. An error is only reported, since the panel's
    /// prune deletes what stays.
    pub async fn clean_up(&self) {
        let directory = work_directory(&self.directory(), &self.place(), &self.id);
        let deleted = match self.disk() {
            Ok(disk) => disk.delete_directory(&directory).await,
            Err(error) => Err(error),
        };
        if let Err(error) = deleted {
            laravel::report(error);
        }
    }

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

fn changed_columns() -> laravel::Error {
    laravel::abort_with(403, "the columns that the user may see changed during the export")
}

// In hex, which keeps any key one path segment.
pub(crate) fn owner<U: Authenticatable>(user: &U) -> String {
    hex::encode(serde_json::to_string(&user.auth_id()).unwrap_or_default())
}

// The key that `owner` has in hex, as text.
pub(crate) fn owner_key(owner: &str) -> String {
    key_text(&owner_id(owner))
}

pub(crate) fn owner_id(owner: &str) -> Value {
    unhex(owner)
        .and_then(|key| serde_json::from_str(&key).ok())
        .unwrap_or_else(|| Value::from(owner))
}

// A nested resource's has its parent's slug, without the parent record's key.
pub(crate) fn batch_name(kind: &str, resource: &str, manager: Option<&Managed>, action: Option<&str>) -> String {
    let resource = match parse_record_page_path(resource) {
        Some((parent, _, slug)) => format!("{parent}/{slug}"),
        None => resource.to_owned(),
    };
    let relation = manager.map(|manager| manager.relation.as_str());
    let parts: Vec<&str> = ["halogen", kind, &resource]
        .into_iter()
        .chain(relation)
        .chain(action)
        .collect();
    stored_name(parts.join("."))
}

// A download through another panel or under another tenant, which the user may still reach, finds nothing.
pub(crate) fn workplace_owner(owner: &str, workplace: &Workplace) -> String {
    format!("{owner}/{}", hex::encode(workplace.key()))
}

// The URL of the panel that wrote the file at `path`, as `workplace_owner` names its directory. A run queued outside a
// request has none.
pub(crate) fn panel_url(path: &str) -> Option<String> {
    let key = unhex(path.split('/').nth(2)?)?;
    let (url, _) = key.split_once(' ')?;
    (!url.is_empty()).then(|| url.to_owned())
}

// Under the manager's path, so that a download through another owner's manager finds nothing.
pub(crate) fn place(resource: &str, manager: Option<&Managed>) -> String {
    match manager {
        Some(manager) => manager.path(resource),
        None => resource.to_owned(),
    }
}

// The resource's own directory keeps a download through another resource's URL, whose records the user may still list,
// from reaching it.
pub(crate) fn file_path(owner: &str, resource: &str, name: &str) -> String {
    format!("{DIRECTORY}/{owner}/{}/{name}", hex::encode(resource))
}

// By the moment that the file's name, a ULID, holds.
pub(crate) fn is_expired(path: &str, retention: i64) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    let Ok(id) = name.get(..26).unwrap_or_default().parse::<laravel::str::Ulid>() else {
        return false;
    };
    let written = i64::try_from(id.timestamp_ms()).unwrap_or(i64::MAX);
    laravel::now().timestamp().as_millisecond() - written > retention * 1000
}

pub(crate) fn work_directory(owner: &str, resource: &str, id: &str) -> String {
    file_path(owner, resource, id)
}

fn unhex(text: &str) -> Option<String> {
    String::from_utf8(hex::decode(text).ok()?).ok()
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
        let nested = QueuedExport {
            resource: "meetups/12/agenda-items".into(),
            manager: None,
            ..managed.clone()
        };
        assert_eq!(nested.batch_name(), "halogen.export.meetups/agenda-items");
        assert_eq!(owner_key(&managed.owner), "42");
        assert_eq!(owner_key(&hex::encode(r#""01JQ""#)), "01JQ");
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
