//! A resource's records as a CSV file, streamed as it is written.
//!
//! A resource that has `fn export(action: ExportAction<Post>) -> ExportAction<Post>` offers its list's
//! records for download, as the list's search, filters, tab and sort select them, among those of its
//! `query` scope that the policy's `view_any` lets the user list. The rows are read a page at a time
//! and sent as they are written, so the export needs no queue worker, no table of its own and no
//! notification, and never holds the whole file in memory.

mod column;
mod csv;

use std::time::{Duration, Instant};

use laravel::http::Download;
use laravel::stream::{BoxStream, TryStreamExt, try_stream};
use serde_json::Value;

pub use column::{ExportColumn, Sheet};

use crate::table::Table;

/// The most rows an export downloads, unless [`ExportAction::max_rows`] sets another.
pub const MAX_ROWS: u64 = 50_000;

/// How long an export may take, unless [`ExportAction::timeout`] sets another.
pub const TIMEOUT: Duration = Duration::from_secs(300);

/// How many records an export reads with each query, which loads the relations that its columns show
/// with them.
pub const CHUNK_SIZE: u64 = 500;

/// The CSV export of a resource's list, which its `fn export` configures.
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
/// header row. Every cell that a spreadsheet would run as a formula starts with a single quote, unless
/// its column opts out (D12).
pub struct ExportAction<M> {
    columns: Vec<ExportColumn<M>>,
    max_rows: u64,
    timeout: Duration,
}

impl<M: Send + Sync + 'static> ExportAction<M> {
    /// An export of the table's columns as the user sees them, capped at [`MAX_ROWS`] rows and [`TIMEOUT`].
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            max_rows: MAX_ROWS,
            timeout: TIMEOUT,
        }
    }

    /// Changes how the export writes some columns, or adds columns that the table doesn't show (see
    /// [`ExportColumn`]).
    pub fn columns(mut self, columns: impl IntoIterator<Item = ExportColumn<M>>) -> Self {
        self.columns.extend(columns);
        self
    }

    /// Sets the most rows the export downloads, [`MAX_ROWS`] by default. A list that matches more
    /// isn't exported: the user narrows it first.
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

    /// Sets how long the export may take, [`TIMEOUT`] by default. The download stops when it runs
    /// out, and the browser marks it as failed rather than saving a file that looks complete.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// The most rows the export downloads.
    pub fn row_cap(&self) -> u64 {
        self.max_rows
    }

    /// The columns that the export writes from `table`, the table that the user sees.
    pub fn sheet(&self, table: &Table<M>) -> Sheet<M> {
        Sheet::new(table, &self.columns)
    }

    /// The export of the `rows` records of `pages`, which reads them [`CHUNK_SIZE`] at a time, with
    /// the relations that the sheet's columns show, and of at most [`row_cap`](Self::row_cap) of them.
    /// `record` gives each record's JSON with the values of those relation columns.
    /// `#[halogen::resource]` calls it.
    pub fn prepare<F>(
        &self,
        sheet: Sheet<M>,
        rows: u64,
        mut pages: BoxStream<'static, laravel::Result<Vec<M>>>,
        record: F,
    ) -> Export
    where
        F: Fn(&M) -> laravel::Result<Value> + Send + 'static,
    {
        let (max_rows, timeout) = (self.max_rows, self.timeout);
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
            body: Box::pin(body),
        }
    }
}

impl<M: Send + Sync + 'static> Default for ExportAction<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// An export ready to stream, which [`Resource::export`](crate::Resource::export) prepares once the
/// user may list the records.
pub struct Export {
    rows: u64,
    max_rows: u64,
    body: BoxStream<'static, laravel::Result<String>>,
}

impl Export {
    /// How many records the list's search, filters and tab match.
    pub fn rows(&self) -> u64 {
        self.rows
    }

    /// The most rows the export downloads.
    pub fn row_cap(&self) -> u64 {
        self.max_rows
    }

    /// Whether the list matches more records than the export downloads.
    pub fn is_above_row_cap(&self) -> bool {
        self.rows > self.max_rows
    }

    /// The download of the file, named `name`, whose rows are read and sent as the browser takes them.
    pub fn download(self, name: impl Into<String>) -> Download {
        Download::try_stream(name, self.body).content_type("text/csv; charset=utf-8")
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

    #[test]
    fn an_export_that_runs_out_of_time_fails_after_its_header() {
        let action = ExportAction::<Post>::new().timeout(Duration::ZERO);
        let table = Table::<Post>::new().columns((TextColumn::new(Post::TITLE),));
        let pages: BoxStream<'static, laravel::Result<Vec<Post>>> = Box::pin(stream::iter([Ok(vec![Post])]));
        let mut body = action
            .prepare(action.sheet(&table), 1, pages, |_| Ok(json!({ "title": "Hello" })))
            .body;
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
    fn an_export_above_its_row_cap_says_so() {
        let action = ExportAction::<Post>::new().max_rows(2);
        let table = Table::<Post>::new();
        let export = |rows| action.prepare(action.sheet(&table), rows, Box::pin(stream::empty()), |_| Ok(json!({})));
        assert!(!export(2).is_above_row_cap());
        assert!(export(3).is_above_row_cap());
        assert_eq!(ExportAction::<Post>::new().row_cap(), MAX_ROWS);
    }
}
