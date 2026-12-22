//! A resource's records as a file, streamed as it is written, or written by a queue batch and linked
//! to by the panel's notifications: a CSV file, an Excel workbook, or a file of a host's or a plugin's
//! own [`ExportFormat`].
//!
//! A resource that has `fn export(action: ExportAction<Post>) -> ExportAction<Post>` offers its list's
//! records for download: the Export button opens a dialog of the columns to write, checked as the
//! table shows them, the formats that the action offers and how many records the list matches. The
//! export writes the records that the list's search, filters, tab and sort select, among those of the
//! resource's `query` scope, or the records selected in the table, through [`ExportBulkAction`]. The
//! policy's `export` method, or its `view_any` without one, decides who may export
//! ([`ResourceAbility::Export`](crate::ResourceAbility::Export)), on the button, on every request and
//! in every job.
//!
//! The rows are read a page at a time and sent as they are written, so the export needs no queue
//! worker, no table of its own and no notification, and never holds the whole file in memory. An
//! export above the row cap, an export that is [`queued`](ExportAction::queued) and an export to a
//! format that can't stream, as XLSX can't, run over a queue batch instead: the file waits on the
//! panel's files disk, or the action's [`file_disk`](ExportAction::file_disk), and a database
//! notification links its initiator, and only them, to it (see [`QueuedExport`]).

mod bulk;
mod column;
pub(crate) mod csv;
mod format;
pub(crate) mod queued;
pub(crate) mod spec;
#[cfg(feature = "xlsx")]
mod xlsx;

use std::marker::PhantomData;
use std::sync::Arc;
use std::time::Duration;

use laravel::time::ZonedDateTimeArithmetic;

pub use bulk::ExportBulkAction;
pub use column::{ExportColumn, IntoExportColumns, SEPARATOR, Sheet};
#[cfg(feature = "xlsx")]
pub use format::Xlsx;
pub use format::{Csv, ExportFormat, ExportedColumn, IntoExportFormats};
pub(crate) use queued::{
    DIRECTORY, batch_name, file_path, owner, owner_id, owner_key, panel_url, place, work_directory, workplace_owner,
};
pub use queued::{ExportJobs, QueuedExport, RANGE_ROWS};
pub(crate) use spec::{Export, ExportRequest, ExportSpec};

use crate::action::Input;
use crate::dialog_options::OptionsForm;
use crate::form::{FormComponent, IntoComponents};
use crate::model_column::RelationKey;

/// The most rows an export streams, unless [`ExportAction::max_rows`] sets another.
pub const MAX_ROWS: u64 = 50_000;

/// How long a streamed export may take, unless [`ExportAction::timeout`] sets another.
pub const TIMEOUT: Duration = Duration::from_secs(300);

/// How many records an export reads with each query, which loads the relations that its columns show
/// with them, whether it streams or a job of a queued export reads its range.
pub(crate) const CHUNK_SIZE: u64 = 500;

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
    spec: ExportSpec,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for ExportAction<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_tuple("ExportAction").field(&self.spec).finish()
    }
}

impl<M: Send + Sync + 'static> ExportAction<M> {
    /// A CSV export of the table's columns as the user sees them, streamed up to [`MAX_ROWS`] rows
    /// within [`TIMEOUT`], and queued above.
    pub fn new() -> Self {
        Self {
            spec: ExportSpec {
                columns: Vec::new(),
                relation_keys: Vec::new(),
                max_rows: MAX_ROWS,
                timeout: TIMEOUT,
                is_queued: false,
                formats: vec![Arc::new(Csv)],
                file_disk: None,
                is_selected: true,
                options: None,
            },
            model: PhantomData,
        }
    }

    /// The export that `#[halogen::resource]` builds, which names its relation columns by `keys`,
    /// read from the paths of their relations in the resource's `table()` and `export()`.
    pub fn with_relation_keys(keys: impl IntoIterator<Item = RelationKey>) -> Self {
        let mut action = Self::new();
        action.spec.relation_keys.extend(keys);
        action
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
        for ExportColumn { mut column, .. } in columns.into_export_columns() {
            column.name_relation(&self.spec.relation_keys);
            self.spec.columns.push(column);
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
        self.spec.max_rows = rows;
        self
    }

    /// Sets how long a streamed export may take, [`TIMEOUT`] by default. The download stops when it
    /// runs out, and the browser marks it as failed rather than saving a file that looks complete.
    pub fn timeout(mut self, timeout: impl Into<ZonedDateTimeArithmetic>) -> Self {
        self.spec.timeout = crate::time::exact(timeout);
        self
    }

    /// Exports over a queue batch whatever the list's size: the list opens again at once, and a
    /// database notification links the user to the file once it is written. The panel needs
    /// database notifications (`Panel::database_notifications`), or it fails to boot.
    pub fn queued(mut self) -> Self {
        self.spec.is_queued = true;
        self
    }

    /// Sets the kinds of file that the dialog offers, in their order, [`Csv`] alone by default: one
    /// format, an array of one kind or a tuple of different kinds, as `(Xlsx, Csv)` or a plugin's
    /// format beside them. The dialog chooses the first until the user picks another, and offers each
    /// once. A format that can't stream, as [`Xlsx`] can't, always runs over a queue batch.
    ///
    /// # Panics
    ///
    /// When it offers no format, or a format's ID isn't kebab case.
    #[track_caller]
    pub fn formats(mut self, formats: impl IntoExportFormats) -> Self {
        let mut chosen: Vec<Arc<dyn ExportFormat>> = Vec::new();
        for format in formats.into_export_formats() {
            assert!(
                crate::schema::names::is_kebab(format.id()),
                "the export format ID `{}` isn't kebab case, as `json-lines`",
                format.id()
            );
            if !chosen.iter().any(|other| other.id() == format.id()) {
                chosen.push(format);
            }
        }
        assert!(!chosen.is_empty(), "an export offers at least one format");
        self.spec.formats = chosen;
        self
    }

    /// Starts the dialog with every column unchecked, so that the user chooses each one. Otherwise
    /// it starts with the columns that the table shows checked, but those that it hides until the
    /// user shows them.
    pub fn without_default_selection(mut self) -> Self {
        self.spec.is_selected = false;
        self
    }

    /// Asks the user for options in the export's dialog, under the columns and the kind of file:
    /// `components` are the fields of the input `I`, as an action's modal takes them.
    /// [`ExportColumn::state_with_options`] and [`ExportColumn::format_with_options`] read what the
    /// user chose.
    ///
    /// ```ignore
    /// action
    ///     .columns((ExportColumn::new(Subscriber::email)
    ///         .state_with_options(|reader: &Subscriber, options: &ReportOptions| reader.address(options.masked)),))
    ///     .options::<ReportOptions>((Toggle::new(ReportOptions::masked).label("Mask the addresses"),))
    /// ```
    ///
    /// # Panics
    ///
    /// When a field uploads files, or the fields can't be an action's modal's.
    #[track_caller]
    pub fn options<I: Input + Sync>(mut self, components: impl IntoComponents<dyn FormComponent<I>>) -> Self {
        self.spec.options = Some(OptionsForm::new("export", components));
        self
    }

    /// Keeps the files of the queued exports on the disk named `disk` rather than on the panel's
    /// `files_disk`. The panel fails to boot when the disk isn't configured, or is public without
    /// `Panel::allow_public_files_disk`.
    pub fn file_disk(mut self, disk: impl Into<String>) -> Self {
        self.spec.file_disk = Some(disk.into());
        self
    }
}

impl<M: Send + Sync + 'static> Default for ExportAction<M> {
    fn default() -> Self {
        Self::new()
    }
}
