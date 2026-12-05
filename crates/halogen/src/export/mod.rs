//! A resource's records as a CSV file, streamed as it is written, or as a file that a queue batch
//! writes and the panel's notifications link to.
//!
//! A resource that has `fn export(action: ExportAction<Post>) -> ExportAction<Post>` offers its list's
//! records for download, as the list's search, filters, tab and sort select them, among those of its
//! `query` scope that the policy's `view_any` lets the user list. The rows are read a page at a time
//! and sent as they are written, so the export needs no queue worker, no table of its own and no
//! notification, and never holds the whole file in memory.
//!
//! An export above the row cap, an export that is [`queued`](ExportAction::queued) and an XLSX export
//! run over a queue batch instead, when the panel has database notifications: the file waits on the
//! panel's files disk, or the action's [`file_disk`](ExportAction::file_disk), and a notification
//! links its initiator, and only them, to it (see [`QueuedExport`]).

mod column;
pub(crate) mod csv;
mod queued;
#[cfg(feature = "xlsx")]
mod xlsx;

use std::time::{Duration, Instant};

use laravel::http::Download;
use laravel::stream::{BoxStream, TryStreamExt, try_stream};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use column::{ExportColumn, Sheet};
pub use queued::QueuedExport;
pub(crate) use queued::{DIRECTORY, file_path, owner, work_directory};

use crate::resource::TableQuery;
use crate::table::Table;

/// The most rows an export streams, unless [`ExportAction::max_rows`] sets another.
pub const MAX_ROWS: u64 = 50_000;

/// How long a streamed export may take, unless [`ExportAction::timeout`] sets another.
pub const TIMEOUT: Duration = Duration::from_secs(300);

/// How many records an export reads with each query, which loads the relations that its columns show
/// with them, and how many each job of a queued export writes.
pub const CHUNK_SIZE: u64 = 500;

/// The kind of file that an export writes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    /// A CSV file in UTF-8, with a byte order mark for Excel.
    #[default]
    Csv,
    /// An Excel workbook, whose cells hold text and numbers, never formulas, and whose rows go on over
    /// more sheets beyond what one holds. A workbook is a zip archive, which can't be sent as it is
    /// written, so an XLSX export is always queued. It needs the `xlsx` feature, which is on by
    /// default.
    #[cfg(feature = "xlsx")]
    Xlsx,
}

impl ExportFormat {
    /// The file's extension.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            #[cfg(feature = "xlsx")]
            Self::Xlsx => "xlsx",
        }
    }

    /// The file's media type.
    pub fn content_type(self) -> &'static str {
        match self {
            Self::Csv => "text/csv; charset=utf-8",
            #[cfg(feature = "xlsx")]
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        }
    }

    /// Whether the file can be sent as it is written, which a workbook can't.
    fn is_streamed(self) -> bool {
        match self {
            Self::Csv => true,
            #[cfg(feature = "xlsx")]
            Self::Xlsx => false,
        }
    }
}

/// The export of a resource's list, which its `fn export` configures.
///
/// ```ignore
/// fn export(action: ExportAction<Post>) -> ExportAction<Post> {
///     action
///         .columns([ExportColumn::new(Post::canonical_url).label("Original URL")])
///         .max_rows(20_000)
/// }
/// ```
///
/// The file has the table's columns as the user sees them, with what [`ExportColumn`]s change, and a
/// header row. Every cell of a CSV file that a spreadsheet would run as a formula starts with a single
/// quote, unless its column opts out (D12).
pub struct ExportAction<M> {
    columns: Vec<ExportColumn<M>>,
    max_rows: u64,
    timeout: Duration,
    is_queued: bool,
    format: ExportFormat,
    file_disk: Option<String>,
}

impl<M: Send + Sync + 'static> ExportAction<M> {
    /// A CSV export of the table's columns as the user sees them, streamed up to [`MAX_ROWS`] rows
    /// within [`TIMEOUT`], and queued above.
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            max_rows: MAX_ROWS,
            timeout: TIMEOUT,
            is_queued: false,
            format: ExportFormat::Csv,
            file_disk: None,
        }
    }

    /// Changes how the export writes some columns, or adds columns that the table doesn't show (see
    /// [`ExportColumn`]).
    pub fn columns(mut self, columns: impl IntoIterator<Item = ExportColumn<M>>) -> Self {
        self.columns.extend(columns);
        self
    }

    /// Sets the most rows that the export streams during the request, [`MAX_ROWS`] by default. A list
    /// that matches more is exported over a queue batch, when the panel has database notifications to
    /// send its link with; without them, the user narrows it first.
    ///
    /// # Panics
    ///
    /// When `rows` is 0.
    #[track_caller]
    pub fn max_rows(mut self, rows: u64) -> Self {
        assert!(rows > 0, "an export downloads at least one row");
        self.max_rows = rows;
        self
    }

    /// Sets how long a streamed export may take, [`TIMEOUT`] by default. The download stops when it
    /// runs out, and the browser marks it as failed rather than saving a file that looks complete.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Exports over a queue batch whatever the list's size: the list opens again at once, and a
    /// database notification links the user to the file once it is written. The panel needs
    /// database notifications (`Panel::database_notifications`).
    pub fn queued(mut self) -> Self {
        self.is_queued = true;
        self
    }

    /// Sets the kind of file, [`ExportFormat::Csv`] by default. An XLSX export is queued.
    pub fn format(mut self, format: ExportFormat) -> Self {
        self.format = format;
        self
    }

    /// Keeps the files of the queued exports on the disk named `disk` rather than on the panel's
    /// `files_disk`. The panel fails to boot when the disk isn't configured, or is public without
    /// `Panel::allow_public_files_disk`.
    pub fn file_disk(mut self, disk: impl Into<String>) -> Self {
        self.file_disk = Some(disk.into());
        self
    }

    /// The disk that [`file_disk`](Self::file_disk) named, if any.
    pub fn file_disk_name(&self) -> Option<&str> {
        self.file_disk.as_deref()
    }

    /// The most rows the export streams.
    pub fn row_cap(&self) -> u64 {
        self.max_rows
    }

    /// Whether every export is queued: the action is [`queued`](Self::queued), or writes XLSX.
    pub fn is_queued(&self) -> bool {
        self.is_queued || !self.format.is_streamed()
    }

    /// The columns that the export writes from `table`, the table that the user sees.
    pub fn sheet(&self, table: &Table<M>) -> Sheet<M> {
        Sheet::new(table, &self.columns)
    }

    /// The export of the `rows` records that `query` selects, whose `pages` it reads [`CHUNK_SIZE`] at a
    /// time, with the relations that the sheet's columns show, and of at most
    /// [`row_cap`](Self::row_cap) of them when it streams. `record` gives each record's JSON with the
    /// values of those relation columns. `#[halogen::resource]` calls it.
    pub fn prepare<F>(
        &self,
        sheet: Sheet<M>,
        rows: u64,
        query: TableQuery,
        mut pages: BoxStream<'static, laravel::Result<Vec<M>>>,
        record: F,
    ) -> Export
    where
        F: Fn(&M) -> laravel::Result<Value> + Send + 'static,
    {
        let (max_rows, timeout) = (self.max_rows, self.timeout);
        let columns = sheet.queued_columns();
        let deadline = Instant::now() + timeout;
        let remaining = move || match deadline.saturating_duration_since(Instant::now()) {
            Duration::ZERO => Err(laravel::abort_with(
                504,
                format!("the export didn't finish within {timeout:?}"),
            )),
            remaining => Ok(remaining),
        };
        let body = try_stream! {
            yield sheet.header();
            let mut written = 0;
            while written < max_rows {
                let Some(mut page) = laravel::task::timeout(remaining()?, pages.try_next()).await?? else {
                    break;
                };
                page.truncate(usize::try_from(max_rows - written).unwrap_or(usize::MAX));
                written += page.len() as u64;
                let mut lines = String::new();
                for model in &page {
                    lines.push_str(&sheet.row(model, &record(model)?));
                }
                yield lines;
            }
        };
        Export {
            rows,
            max_rows,
            is_queued: self.is_queued(),
            format: self.format,
            file_disk: self.file_disk.clone(),
            query,
            columns,
            body: Box::pin(body),
        }
    }
}

impl<M: Send + Sync + 'static> Default for ExportAction<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// An export ready to stream or to queue, which [`Resource::export`](crate::Resource::export)
/// prepares once the user may list the records.
pub struct Export {
    rows: u64,
    max_rows: u64,
    is_queued: bool,
    format: ExportFormat,
    file_disk: Option<String>,
    query: TableQuery,
    columns: Vec<queued::QueuedColumn>,
    body: BoxStream<'static, laravel::Result<String>>,
}

impl Export {
    /// How many records the list's search, filters and tab match.
    pub fn rows(&self) -> u64 {
        self.rows
    }

    /// The most rows the export streams.
    pub fn row_cap(&self) -> u64 {
        self.max_rows
    }

    /// Whether the list matches more records than the export streams.
    pub fn is_above_row_cap(&self) -> bool {
        self.rows > self.max_rows
    }

    /// Whether the action queues every export, whatever the list's size.
    pub fn is_always_queued(&self) -> bool {
        self.is_queued
    }

    /// Whether the export runs over a queue batch: it always does, or the list is above the row cap.
    pub fn is_queued(&self) -> bool {
        self.is_queued || self.is_above_row_cap()
    }

    /// The download of the CSV file, named `name`, whose rows are read and sent as the browser takes
    /// them.
    pub fn download(self, name: impl Into<String>) -> Download {
        Download::try_stream(name, self.body).content_type(ExportFormat::Csv.content_type())
    }

    /// The CSV file's text, as its download streams it, which `halogen::testing` reads whole.
    pub(crate) fn into_body(self) -> BoxStream<'static, laravel::Result<String>> {
        self.body
    }

    /// The export as the jobs of the resource `resource` write it for `user`, into a file of their own
    /// on the action's file disk, or else on `files_disk`, the panel's.
    pub fn into_queued<U: laravel::auth::Authenticatable>(
        self,
        resource: &str,
        user: &U,
        files_disk: Option<&str>,
    ) -> QueuedExport {
        let disk = self.file_disk.or_else(|| files_disk.map(str::to_owned));
        QueuedExport::new(resource, user, self.query, self.columns, self.format, self.rows, disk)
    }
}

#[cfg(test)]
mod tests {
    use std::task::{Context, Poll, Waker};

    use laravel::stream;
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::TextColumn;

    fn prepare(action: &ExportAction<Post>, table: &Table<Post>, rows: u64) -> Export {
        action.prepare(
            action.sheet(table),
            rows,
            TableQuery::default(),
            Box::pin(stream::iter([Ok(vec![Post])])),
            |_| Ok(json!({ "title": "Hello" })),
        )
    }

    #[test]
    fn an_export_that_runs_out_of_time_fails_after_its_header() {
        let action = ExportAction::<Post>::new().timeout(Duration::ZERO);
        let table = Table::<Post>::new().columns((TextColumn::new(Post::TITLE),));
        let mut body = prepare(&action, &table, 1).body;
        let mut context = Context::from_waker(Waker::noop());
        match body.as_mut().poll_next(&mut context) {
            Poll::Ready(Some(Ok(header))) => assert_eq!(header, "\u{feff}Title\r\n"),
            _ => panic!("the header comes first"),
        }
        match body.as_mut().poll_next(&mut context) {
            Poll::Ready(Some(Err(error))) => assert_eq!(error.status(), 504),
            _ => panic!("the export fails once its time is out"),
        }
    }

    #[test]
    fn an_export_above_its_row_cap_is_queued() {
        let action = ExportAction::<Post>::new().max_rows(2);
        let table = Table::<Post>::new();
        assert!(!prepare(&action, &table, 2).is_above_row_cap());
        assert!(!prepare(&action, &table, 2).is_queued());
        assert!(prepare(&action, &table, 3).is_above_row_cap());
        assert!(prepare(&action, &table, 3).is_queued());
        assert_eq!(ExportAction::<Post>::new().row_cap(), MAX_ROWS);
    }

    #[test]
    #[cfg(feature = "xlsx")]
    fn a_queued_or_xlsx_export_is_queued_whatever_its_size() {
        let table = Table::<Post>::new();
        let queued = ExportAction::<Post>::new().queued();
        assert!(queued.is_queued() && prepare(&queued, &table, 1).is_queued());
        let xlsx = ExportAction::<Post>::new().format(ExportFormat::Xlsx);
        assert!(xlsx.is_queued() && prepare(&xlsx, &table, 0).is_always_queued());
        assert!(!ExportAction::<Post>::new().is_queued());
    }
}
