//! A resource's records as a CSV file, streamed as it is written, or as a file that a queue batch
//! writes and the panel's notifications link to.
//!
//! A resource that has `fn export(action: ExportAction<Post>) -> ExportAction<Post>` offers its list's
//! records for download: the Export button opens a dialog of the columns to write, checked as the
//! table shows them, the formats that the action allows and how many records the list matches. The
//! export writes the records that the list's search, filters, tab and sort select, among those of the
//! resource's `query` scope, or the records selected in the table, through [`ExportBulkAction`]. The
//! policy's `export` method, or its `view_any` without one, decides who may export
//! ([`ResourceAbility::Export`](crate::ResourceAbility::Export)), on the button, on every request and
//! in every job.
//!
//! The rows are read a page at a time and sent as they are written, so the export needs no queue
//! worker, no table of its own and no notification, and never holds the whole file in memory. An
//! export above the row cap, an export that is [`queued`](ExportAction::queued) and an XLSX export
//! run over a queue batch instead: the file waits on the panel's files disk, or the action's
//! [`file_disk`](ExportAction::file_disk), and a database notification links its initiator, and only
//! them, to it (see [`QueuedExport`]).

mod bulk;
mod column;
pub(crate) mod csv;
mod queued;
#[cfg(feature = "xlsx")]
mod xlsx;

use std::time::{Duration, Instant};

use laravel::http::Download;
use laravel::stream::{BoxStream, TryStreamExt, try_stream};
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use bulk::ExportBulkAction;
pub use column::{ExportColumn, IntoExportColumns, SEPARATOR, Sheet};
pub(crate) use queued::{DIRECTORY, file_path, origin_owner, owner, work_directory};
pub use queued::{ExportJobs, PLAN_TIMEOUT, QueuedExport, RANGE_ROWS};

use crate::http::PanelUser;
use crate::model_column::RelationKey;
use crate::resource::TableQuery;
use crate::schema;
use crate::table::Table;

/// The most rows an export streams, unless [`ExportAction::max_rows`] sets another.
pub const MAX_ROWS: u64 = 50_000;

/// How long a streamed export may take, unless [`ExportAction::timeout`] sets another.
pub const TIMEOUT: Duration = Duration::from_secs(300);

/// How many records an export reads with each query, which loads the relations that its columns show
/// with them, whether it streams or a job of a queued export reads its range.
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

    fn to_schema(self) -> schema::ExportFormat {
        match self {
            Self::Csv => schema::ExportFormat::Csv,
            #[cfg(feature = "xlsx")]
            Self::Xlsx => schema::ExportFormat::Xlsx,
        }
    }
}

/// What the user asks of an export, as the export's dialog sends it to `POST {resource}/exports`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportRequest {
    /// The list's search, filters, tab and sort, which select the records and their order.
    pub query: TableQuery,
    /// The names of the columns to write, in any order: the file keeps the sheet's. None writes those
    /// that the dialog starts with checked.
    pub columns: Option<Vec<String>>,
    /// The kind of file, or the first that the action allows.
    pub format: Option<ExportFormat>,
    /// The route keys of the records selected in the table, which [`ExportBulkAction`] exports among
    /// those that the query selects: at most the table's `max_selectable_records`. None exports every
    /// record that the query selects.
    pub keys: Option<Vec<String>>,
    /// The route keys of the records that a selection of every matching record leaves out, which
    /// the export leaves out too when `keys` is none.
    #[serde(default)]
    pub except: Vec<String>,
}

/// The export of a resource's list, which its `fn export` configures.
///
/// ```ignore
/// fn export(action: ExportAction<Post>) -> ExportAction<Post> {
///     action
///         .columns((
///             ExportColumn::new(Post::canonical_url).label("Original URL"),
///             ExportColumn::relationship(Post::tags, Tag::name).label("Tags"),
///         ))
///         .max_rows(20_000)
/// }
/// ```
///
/// The file has the columns that the user checks in the dialog, among the table's columns as the user
/// sees them and those that [`ExportColumn`]s add, and a header row. Every cell of a CSV file that a
/// spreadsheet would run as a formula starts with a single quote, unless its column opts out (D12).
pub struct ExportAction<M> {
    columns: Vec<ExportColumn<M>>,
    relation_keys: Vec<RelationKey>,
    max_rows: u64,
    timeout: Duration,
    is_queued: bool,
    formats: Vec<ExportFormat>,
    file_disk: Option<String>,
    is_selected: bool,
}

impl<M> std::fmt::Debug for ExportAction<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ExportAction")
            .field("max_rows", &self.max_rows)
            .field("is_queued", &self.is_queued)
            .field("file_disk", &self.file_disk)
            .field("is_selected", &self.is_selected)
            .finish_non_exhaustive()
    }
}

impl<M: Send + Sync + 'static> ExportAction<M> {
    /// A CSV export of the table's columns as the user sees them, streamed up to [`MAX_ROWS`] rows
    /// within [`TIMEOUT`], and queued above.
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            relation_keys: Vec::new(),
            max_rows: MAX_ROWS,
            timeout: TIMEOUT,
            is_queued: false,
            formats: vec![ExportFormat::Csv],
            file_disk: None,
            is_selected: true,
        }
    }

    /// The export that `#[halogen::resource]` builds, which names its relation columns by `keys`,
    /// read from the paths of their relations in the resource's `table()` and `export()`.
    pub fn with_relation_keys(keys: impl IntoIterator<Item = RelationKey>) -> Self {
        Self {
            relation_keys: keys.into_iter().collect(),
            ..Self::new()
        }
    }

    /// Changes how the export writes some columns, or adds columns that the table doesn't show (see
    /// [`ExportColumn`]). Pass a tuple to mix columns of several value types.
    ///
    /// # Panics
    ///
    /// When a relation column's relation has no name, because the export isn't a
    /// `#[halogen::resource]`'s, or its `export()` doesn't write the relation as a path.
    #[track_caller]
    pub fn columns(mut self, columns: impl IntoExportColumns<M>) -> Self {
        for mut column in columns.into_export_columns() {
            column.column.name_relation(&self.relation_keys);
            self.columns.push(column);
        }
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
    /// database notifications (`Panel::database_notifications`), or it fails to boot.
    pub fn queued(mut self) -> Self {
        self.is_queued = true;
        self
    }

    /// Sets the kinds of file that the dialog offers, [`ExportFormat::Csv`] alone by default; the
    /// first is chosen until the user picks another. An XLSX export is queued, so an export that
    /// offers it needs the panel's database notifications, or the panel fails to boot.
    ///
    /// # Panics
    ///
    /// When `formats` is empty.
    #[track_caller]
    pub fn formats(mut self, formats: impl IntoIterator<Item = ExportFormat>) -> Self {
        let mut chosen: Vec<ExportFormat> = Vec::new();
        for format in formats {
            if !chosen.contains(&format) {
                chosen.push(format);
            }
        }
        assert!(!chosen.is_empty(), "an export writes at least one kind of file");
        self.formats = chosen;
        self
    }

    /// Starts the dialog with every column unchecked, so that the user chooses each one. Otherwise
    /// it starts with the columns that the table shows checked, but those that it hides until the
    /// user shows them.
    pub fn without_default_selection(mut self) -> Self {
        self.is_selected = false;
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

    /// Whether an export may run over a queue batch whatever the list's size: the action is
    /// [`queued`](Self::queued), or offers a format that can't stream, such as XLSX. The panel needs
    /// database notifications to send the file's link then.
    pub fn can_queue(&self) -> bool {
        self.is_queued || self.formats.iter().any(|format| !format.is_streamed())
    }

    /// Every column that the export may write from `table`, the table that the user sees.
    pub fn sheet(&self, table: &Table<M>) -> Sheet<M> {
        Sheet::new(table, &self.columns, self.is_selected)
    }

    /// The export as the dialog of a user who sees `table` offers it.
    pub fn to_schema(&self, table: &Table<M>) -> schema::Exporter {
        schema::Exporter {
            columns: self.sheet(table).to_schema(),
            formats: self.formats.iter().map(|format| format.to_schema()).collect(),
        }
    }

    /// The columns that `request` chooses from `table`, the table that the user sees, and the kind of
    /// file it asks for. A column that the sheet doesn't have, a choice of none, and a kind of file
    /// that the action doesn't offer are a `422`.
    pub async fn choose<U: PanelUser>(
        &self,
        table: &Table<M>,
        request: &ExportRequest,
    ) -> laravel::Result<(Sheet<M>, ExportFormat)> {
        let panel = crate::panel::current::<U>().await?;
        let format = match request.format {
            None => self.formats[0],
            Some(format) if self.formats.contains(&format) => format,
            Some(_) => {
                let message = panel.trans("exports.format.unknown", &[]);
                return Err(InvalidInput::new().with("format", message).into());
            }
        };
        let sheet = self
            .sheet(table)
            .select(request.columns.as_deref())
            .map_err(|refused| {
                let message = match refused {
                    Some(column) => panel.trans("exports.columns.unknown", &[("column", &column)]),
                    None => panel.trans("exports.columns.required", &[]),
                };
                laravel::Error::from(InvalidInput::new().with("columns", message))
            })?;
        Ok((sheet, format))
    }

    /// The export of the `rows` records that `request` selects, as a `format` file of the columns of
    /// `sheet`, whose `pages` it reads [`CHUNK_SIZE`] at a time, with the relations that the sheet's
    /// columns show, and of at most [`row_cap`](Self::row_cap) of them when it streams. `record` gives
    /// each record's JSON with the values of those relation columns. `#[halogen::resource]` calls it.
    pub fn prepare<F>(
        &self,
        (sheet, format): (Sheet<M>, ExportFormat),
        rows: u64,
        request: ExportRequest,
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
            is_queued: self.is_queued || !format.is_streamed(),
            format,
            file_disk: self.file_disk.clone(),
            request,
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

/// An export ready to stream or to queue, which [`ResourceExports::export`](crate::ResourceExports::export)
/// prepares once the user may export the records.
pub struct Export {
    rows: u64,
    max_rows: u64,
    is_queued: bool,
    format: ExportFormat,
    file_disk: Option<String>,
    request: ExportRequest,
    columns: Vec<queued::QueuedColumn>,
    body: BoxStream<'static, laravel::Result<String>>,
}

impl std::fmt::Debug for Export {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Export")
            .field("rows", &self.rows)
            .field("max_rows", &self.max_rows)
            .field("is_queued", &self.is_queued)
            .field("file_disk", &self.file_disk)
            .finish_non_exhaustive()
    }
}

impl Export {
    /// How many records the list's search, filters and tab, or the selection, match.
    pub fn rows(&self) -> u64 {
        self.rows
    }

    /// The most rows the export streams.
    pub fn row_cap(&self) -> u64 {
        self.max_rows
    }

    /// The kind of file the export writes.
    pub fn format(&self) -> ExportFormat {
        self.format
    }

    /// Whether the list matches more records than the export streams.
    pub fn is_above_row_cap(&self) -> bool {
        self.rows > self.max_rows
    }

    /// Whether the export runs over a queue batch whatever the list's size: the action is queued, or
    /// the file is a workbook.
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
        QueuedExport::new(resource, user, self.request, self.columns, self.format, disk)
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
            (action.sheet(table), ExportFormat::Csv),
            rows,
            ExportRequest::default(),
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
    fn a_queued_export_or_one_that_offers_xlsx_may_queue_whatever_its_size() {
        let table = Table::<Post>::new();
        let queued = ExportAction::<Post>::new().queued();
        assert!(queued.can_queue() && prepare(&queued, &table, 1).is_queued());
        let xlsx = ExportAction::<Post>::new().formats([ExportFormat::Csv, ExportFormat::Xlsx]);
        assert!(xlsx.can_queue());
        let workbook = xlsx.prepare(
            (xlsx.sheet(&table), ExportFormat::Xlsx),
            0,
            ExportRequest::default(),
            Box::pin(stream::iter([])),
            |_| Ok(Value::Null),
        );
        assert!(workbook.is_always_queued());
        assert!(!prepare(&xlsx, &table, 0).is_queued(), "its CSV file streams");
        assert!(!ExportAction::<Post>::new().can_queue());
    }

    #[test]
    #[cfg(feature = "xlsx")]
    fn the_dialog_offers_the_formats_in_their_order_once_each() {
        let table = Table::<Post>::new().columns((TextColumn::new(Post::TITLE),));
        let action = ExportAction::<Post>::new()
            .formats([ExportFormat::Xlsx, ExportFormat::Csv, ExportFormat::Xlsx])
            .without_default_selection();
        let schema = serde_json::to_value(action.to_schema(&table)).unwrap();
        assert_eq!(
            schema,
            json!({ "columns": [{ "name": "title", "label": "Title" }], "formats": ["xlsx", "csv"] })
        );
    }
}
