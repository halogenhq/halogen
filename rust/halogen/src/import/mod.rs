//! A resource's records written from a CSV file or an Excel workbook, over a durable workflow.
//!
//! A resource that has `fn import(action: ImportAction<Subscriber>) -> ImportAction<Subscriber>`
//! offers an Import button above its list. Its dialog maps the file's columns to the import's. The
//! panel reads the file during the request, and refuses it at the first of its caps that it reaches,
//! of bytes, rows, columns and a cell's bytes, before it reads the rest. It keeps the rows on its files
//! disk, or the import's [`file_disk`](ImportAction::file_disk), in a file for each
//! [`chunk_size`](ImportAction::chunk_size) rows, and starts the import's workflow (see
//! [`DurableImport`]): queue batches of a job for each chunk, then a notification that tells the user
//! who asked for the import how many rows it wrote, and links them to a CSV file of the rows that
//! failed.
//!
//! Each row is written through the resource's form, as the create and edit pages write it: the form's
//! typed rules validate it, the policy's `create` or `update` authorizes it, the query scope bounds
//! the records it may update, and the hooks and write events run. A row that fails any of them lands
//! in the failures' file with its reason, and the other rows are written. Each job checks the panel's
//! access rule again before it writes, and a file of more than [`max_rows`](ImportAction::max_rows)
//! rows is refused before any is written.
//!
//! The workflow survives a worker that stops: a chunk records each row that it wrote in the
//! [`IMPORTED_ROWS_TABLE`] table, in the transaction of the row's write, so a chunk that runs again
//! skips the rows already written rather than writing them twice.
//!
//! `#[halogen::resource]` generates the workflow, its jobs and its callback for each resource in the
//! host crate, as it does a queued export's (see [`QueuedExport`](crate::export::QueuedExport)).

mod column;
pub(crate) mod csv;
mod workflow;
#[cfg(feature = "xlsx")]
mod xlsx;

use std::borrow::Cow;
use std::marker::PhantomData;

use laravel::auth::Authenticatable;
use laravel::storage::Disk;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use column::Column;
pub use column::ImportColumn;
use laravel::workflow::RunId;
pub use workflow::{BATCH_CHUNKS, DurableImport, IMPORTED_ROWS_TABLE, ImportedRow, RECORD_LOCK_SECONDS, record_lock};

use crate::export::{self, file_path, owner, work_directory};
use crate::form::{Form, FormValue, disk};
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::panel::AnyPanel;
use crate::relation_manager::{Managed, reach};
use crate::resource::ResourceAbility;
use crate::schema::{self, Status};
use crate::workplace::Workplace;
use crate::{ModelColumn, Notification, NotificationAction, Resource};

/// The most rows a file may hold, unless [`ImportAction::max_rows`] sets another.
pub const MAX_ROWS: u64 = 10_000;

/// How many rows each job of an import writes, unless [`ImportAction::chunk_size`] sets another.
pub const CHUNK_SIZE: u64 = 100;

/// The most bytes a file may hold, unless [`ImportAction::max_bytes`] sets another: 20 MiB.
pub const MAX_BYTES: u64 = 20 << 20;

/// How many times its [`max_bytes`](ImportAction::max_bytes) a workbook's files may unpack to.
pub const MAX_UNPACKED_RATIO: u64 = 10;

/// The most columns a row of a file may hold.
pub const MAX_COLUMNS: usize = 200;

/// The most bytes a cell of a file may hold: 32 KiB.
pub const MAX_CELL_BYTES: usize = 32 << 10;

/// Why the panel refused a file before it wrote any of its rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refused {
    /// The file is neither CSV nor a workbook, or was cut short.
    Unreadable,
    TooLarge,
    /// The workbook's files unpack to more than [`MAX_UNPACKED_RATIO`] times the import's
    /// `max_bytes`.
    #[cfg(feature = "xlsx")]
    TooLargeUnpacked,
    /// The file has no row after its header.
    Empty,
    TooManyRows,
    TooManyColumns,
    /// A cell of the row at this position, counted from 1, holds more than [`MAX_CELL_BYTES`].
    CellTooLong(usize),
}

/// The caps that a file's parse stops at, before it reads the rest.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Caps {
    pub(crate) rows: usize,
    pub(crate) columns: usize,
    pub(crate) cell_bytes: usize,
}

impl Caps {
    /// No caps, for a file that the panel wrote itself.
    pub(crate) const NONE: Self = Self {
        rows: usize::MAX,
        columns: usize::MAX,
        cell_bytes: usize::MAX,
    };

    /// Whether a row may follow the `read` rows before it.
    pub(crate) fn check_row(self, read: usize) -> Result<(), Refused> {
        if read >= self.rows {
            Err(Refused::TooManyRows)
        } else {
            Ok(())
        }
    }

    /// Whether a row may hold `count` cells.
    pub(crate) fn check_columns(self, count: usize) -> Result<(), Refused> {
        if count > self.columns {
            Err(Refused::TooManyColumns)
        } else {
            Ok(())
        }
    }

    /// Whether `cell`, of the row after the `read` rows before it, may hold its bytes.
    pub(crate) fn check_cell(self, cell: &str, read: usize) -> Result<(), Refused> {
        if cell.len() > self.cell_bytes {
            Err(Refused::CellTooLong(read + 1))
        } else {
            Ok(())
        }
    }
}

/// Why an import can't run, which [`ImportAction::check`] finds as the panel boots, such as a column
/// that the resource's form has no field for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckImportError(String);

impl std::fmt::Display for CheckImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for CheckImportError {}

/// The import of a resource's records from a CSV file, which its `fn import` configures.
///
/// ```ignore
/// fn import(action: ImportAction<Subscriber>) -> ImportAction<Subscriber> {
///     action
///         .columns([
///             ImportColumn::new(Subscriber::email).required_mapping(),
///             ImportColumn::new(Subscriber::first_name).required_mapping(),
///             ImportColumn::new(Subscriber::interests).label("Editions"),
///         ])
///         .resolve_record(Subscriber::email)
///         .fill_on_create(Subscriber::source, "import")
/// }
/// ```
///
/// Each column writes a field of the resource's form, which validates it. Without
/// [`resolve_record`](Self::resolve_record), each row creates a record.
///
/// The file is CSV, its cells separated by the commas, semicolons, tabs or bars that its header holds
/// most, in UTF-8, UTF-16 or Windows-1252, or the first sheet of an Excel workbook (`.xlsx`) with the
/// `xlsx` feature, which is on by default.
pub struct ImportAction<M> {
    importer: Importer,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for ImportAction<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ImportAction").finish_non_exhaustive()
    }
}

/// An import without its model's type, which the panel's import request and jobs run.
#[derive(Debug, Clone)]
pub struct Importer {
    columns: Vec<Column>,
    max_rows: u64,
    max_bytes: u64,
    header_offset: usize,
    chunk_size: u64,
    resolve: Option<&'static str>,
    is_update_only: bool,
    fills: Map<String, Value>,
    file_disk: Option<String>,
}

impl<M: 'static> ImportAction<M> {
    /// An import without columns, of at most [`MAX_ROWS`] rows, [`CHUNK_SIZE`] to a job.
    pub fn new() -> Self {
        Self {
            importer: Importer {
                columns: Vec::new(),
                max_rows: MAX_ROWS,
                max_bytes: MAX_BYTES,
                header_offset: 0,
                chunk_size: CHUNK_SIZE,
                resolve: None,
                is_update_only: false,
                fills: Map::new(),
                file_disk: None,
            },
            model: PhantomData,
        }
    }

    /// Adds the columns that the import writes, in the dialog's order.
    pub fn columns(mut self, columns: impl IntoIterator<Item = ImportColumn<M>>) -> Self {
        self.importer
            .columns
            .extend(columns.into_iter().map(|column| column.column));
        self
    }

    /// Sets the most rows a file may hold, [`MAX_ROWS`] by default. A larger file is refused before
    /// any row is written.
    ///
    /// # Panics
    ///
    /// When `rows` is 0.
    #[track_caller]
    pub fn max_rows(mut self, rows: u64) -> Self {
        assert!(rows > 0, "an import writes at least one row");
        self.importer.max_rows = rows;
        self
    }

    /// Sets the most bytes a file may hold, [`MAX_BYTES`] by default. A larger file is refused
    /// before it is read, and the import's route takes uploads of that size. A workbook whose files
    /// unpack to more than [`MAX_UNPACKED_RATIO`] times as many bytes is refused before it is
    /// unpacked.
    ///
    /// # Panics
    ///
    /// When `bytes` is 0.
    #[track_caller]
    pub fn max_bytes(mut self, bytes: u64) -> Self {
        assert!(bytes > 0, "an import reads at least one byte");
        self.importer.max_bytes = bytes;
        self
    }

    /// Skips the `rows` rows above the file's header, such as a sign-up sheet's title and date.
    /// Blank rows don't count.
    pub fn header_offset(mut self, rows: usize) -> Self {
        self.importer.header_offset = rows;
        self
    }

    /// Sets how many rows each job writes, [`CHUNK_SIZE`] by default.
    ///
    /// # Panics
    ///
    /// When `size` is 0.
    #[track_caller]
    pub fn chunk_size(mut self, size: u64) -> Self {
        assert!(size > 0, "a job writes at least one row");
        self.importer.chunk_size = size;
        self
    }

    /// Updates the record whose `column` holds the row's value for it, among those of the resource's
    /// query scope, and creates one when none does: an upsert, as Filament's `resolveRecord` with
    /// `firstOrNew`. The value is the one the column's form field writes, after its
    /// `dehydrate_state`, such as an address lowercased. `column` must be an import column.
    pub fn resolve_record<C: ModelColumn<M>>(mut self, column: C) -> Self {
        self.importer.resolve = Some(column.name());
        self
    }

    /// Updates the records that [`resolve_record`](Self::resolve_record) finds and creates none: a
    /// row that finds no record fails, with its reason in the failures' file. The policy's `import`,
    /// or else its `view_any`, decides who may start it, and each row's `update` authorizes it.
    pub fn update_only(mut self) -> Self {
        self.importer.is_update_only = true;
        self
    }

    /// Whether the import only updates records, which [`update_only`](Self::update_only) sets.
    pub fn is_update_only(&self) -> bool {
        self.importer.is_update_only
    }

    /// Writes `value` to `column` when a row creates a record, as `"import"` to a subscriber's
    /// `source`. Its form field validates it as it does a column's.
    pub fn fill_on_create<C>(mut self, column: C, value: impl Into<<C::Value as FormValue>::Input>) -> Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        let value = <C::Value as FormValue>::encode(value.into());
        self.importer.fills.insert(column.name().to_owned(), value);
        self
    }

    /// Keeps the file's rows, and the rows that failed, on the disk named `disk` rather than on the
    /// panel's `files_disk`. The panel fails to boot when the disk isn't configured, or is public
    /// without `Panel::allow_public_files_disk`.
    pub fn file_disk(mut self, disk: impl Into<String>) -> Self {
        self.importer.file_disk = Some(disk.into());
        self
    }

    /// The import without its model's type.
    pub fn importer(&self) -> &Importer {
        &self.importer
    }

    /// Checks that the import can run, when the panel boots: it has columns, each column and each
    /// filled one is a field of `form` that writes its column, no column is imported twice, and the
    /// column that [`resolve_record`](Self::resolve_record) looks records up by is imported.
    pub fn check(&self, form: &Form<M>) -> Result<(), CheckImportError> {
        let importer = &self.importer;
        if importer.columns.is_empty() {
            return Err(CheckImportError(
                "the import has no columns: add them with `columns`".into(),
            ));
        }
        let names = importer.columns.iter().map(|column| column.name);
        for name in names.chain(importer.fills.keys().map(String::as_str)) {
            if !form
                .fields()
                .any(|field| field.name() == name && !field.is_extra_input())
            {
                return Err(CheckImportError(format!(
                    "the import writes `{name}` through the form, which has no field for it: add one"
                )));
            }
        }
        for (index, column) in importer.columns.iter().enumerate() {
            if importer.columns[..index].iter().any(|other| other.name == column.name) {
                return Err(CheckImportError(format!(
                    "the import has two `{}` columns",
                    column.name
                )));
            }
        }
        if let Some(column) = importer
            .columns
            .iter()
            .find(|column| column.fallback.is_some() && column.related.is_none())
        {
            return Err(CheckImportError(format!(
                "the import column `{}` has a fallback, which only a relationship column takes",
                column.name
            )));
        }
        if importer.is_update_only && importer.resolve.is_none() {
            return Err(CheckImportError(
                "the import only updates records, which it finds by `resolve_record`: add it".into(),
            ));
        }
        if let Some(resolve) = importer.resolve
            && importer.column(resolve).is_none()
        {
            return Err(CheckImportError(format!(
                "the import resolves records by `{resolve}`, which it doesn't import: add an `ImportColumn` for it"
            )));
        }
        Ok(())
    }

    /// The import's schema, whose columns are labelled as their form fields unless they set a label.
    pub fn to_schema(&self, form: &Form<M>) -> schema::Importer {
        schema::Importer {
            columns: self
                .importer
                .columns
                .iter()
                .map(|column| schema::ImportColumn {
                    name: column.name.into(),
                    label: column.label.as_ref().map_or_else(
                        || {
                            form.fields()
                                .find(|field| field.name() == column.name)
                                .map(|field| field.label())
                                .unwrap_or_else(|| column.name.into())
                        },
                        Label::text,
                    ),
                    required_mapping: column.required_mapping,
                    guesses: column.guesses.clone(),
                    example: column.example.clone(),
                })
                .collect(),
            max_rows: self.importer.max_rows,
            header_offset: self.importer.header_offset as u64,
        }
    }
}

impl<M: 'static> Default for ImportAction<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl Importer {
    /// The columns that a row which creates a record writes, the import's and those it fills on
    /// create, which the form writes even when it shows their fields disabled or read-only. A row
    /// which updates a record writes only the columns that the file has.
    pub fn names(&self) -> Vec<&str> {
        let names = self.columns.iter().map(|column| column.name);
        names.chain(self.fills.keys().map(String::as_str)).collect()
    }

    /// The column that a row's record is looked up by, when the import updates records.
    pub fn resolve_column(&self) -> Option<&'static str> {
        self.resolve
    }

    /// Adds the values that a row which creates a record fills in to `input`.
    pub fn fill(&self, input: &mut Map<String, Value>) {
        input.extend(self.fills.iter().map(|(name, value)| (name.clone(), value.clone())));
    }

    /// The most rows a file may hold.
    pub fn max_rows(&self) -> u64 {
        self.max_rows
    }

    /// The most bytes a file may hold.
    pub fn max_bytes(&self) -> u64 {
        self.max_bytes
    }

    /// The header and the rows below it of the file `bytes`, refused at the first of the import's caps
    /// that it reaches. A workbook is a ZIP archive, whose first bytes no CSV file starts with, so the
    /// file's bytes rather than its name tell them apart.
    pub(crate) fn read(&self, bytes: &[u8]) -> Result<(Vec<String>, Vec<Vec<String>>), Refused> {
        if bytes.len() as u64 > self.max_bytes {
            return Err(Refused::TooLarge);
        }
        let caps = Caps {
            rows: (self.header_offset + 1).saturating_add(usize::try_from(self.max_rows).unwrap_or(usize::MAX)),
            columns: MAX_COLUMNS,
            cell_bytes: MAX_CELL_BYTES,
        };
        let rows = match bytes.starts_with(b"PK\x03\x04") {
            #[cfg(feature = "xlsx")]
            true => xlsx::read(bytes, caps, self.max_bytes.saturating_mul(MAX_UNPACKED_RATIO))?,
            #[cfg(not(feature = "xlsx"))]
            true => return Err(Refused::Unreadable),
            false => csv::read(bytes, self.header_offset, caps)?,
        };
        let mut rows = rows.into_iter().skip(self.header_offset);
        let headers = rows.next().ok_or(Refused::Empty)?;
        let rows: Vec<_> = rows.collect();
        if rows.is_empty() {
            return Err(Refused::Empty);
        }
        Ok((headers, rows))
    }

    /// The example CSV file that the import's dialog offers: a header of the columns' labels, from
    /// `labels`, and a row of their examples, each cell kept from running as a formula.
    pub(crate) fn example_csv(&self, labels: &schema::Importer) -> String {
        let header = labels.columns.iter().map(|column| (column.label.as_str().into(), true));
        let examples = self
            .columns
            .iter()
            .map(|column| (column.example.as_deref().unwrap_or("").into(), true));
        format!(
            "{}{}{}",
            export::csv::BOM,
            export::csv::line(header),
            export::csv::line(examples)
        )
    }

    /// The disk that [`ImportAction::file_disk`] named, if any.
    pub fn file_disk(&self) -> Option<&str> {
        self.file_disk.as_deref()
    }

    fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|column| column.name == name)
    }

    /// The positions of the file's cells that `mapping` gives the import's
    /// [`sensitive`](ImportColumn::sensitive) columns.
    fn sensitive_cells(&self, mapping: &[(String, usize)]) -> Vec<usize> {
        let is_sensitive = |name: &str| self.column(name).is_some_and(|column| column.is_sensitive);
        mapping
            .iter()
            .filter(|(name, _)| is_sensitive(name))
            .map(|(_, index)| *index)
            .collect()
    }

    /// Which of `headers`, the file's header row, each column reads, by the column's name: the one
    /// that `mapping` names, or for a column that it leaves out, the header that is the column's
    /// label, its name or one of its [`guess`](ImportColumn::guess)es, ignoring case. A `null` in `mapping` leaves the column out. Fails with the message
    /// keys and fields of the columns that the import requires and the file lacks.
    pub(crate) fn map(
        &self,
        headers: &[String],
        mapping: &Map<String, Value>,
        labels: &schema::Importer,
    ) -> Result<Vec<(String, usize)>, Vec<&'static str>> {
        let position = |header: &str| headers.iter().position(|candidate| candidate.trim() == header.trim());
        let guess = |column: &Column| {
            let label = labels.columns.iter().find(|label| label.name == column.name);
            headers.iter().position(|header| {
                let header = header.trim();
                column.guesses().any(|guess| header.eq_ignore_ascii_case(guess.trim()))
                    || label.is_some_and(|label| header.eq_ignore_ascii_case(label.label.trim()))
            })
        };
        let mut mapped = Vec::new();
        let mut missing = Vec::new();
        for column in &self.columns {
            let index = match mapping.get(column.name) {
                Some(Value::String(header)) if !header.trim().is_empty() => position(header),
                Some(_) => None,
                None => guess(column),
            };
            match index {
                Some(index) => mapped.push((column.name.to_owned(), index)),
                None if column.required_mapping => missing.push(column.name),
                None => {}
            }
        }
        if missing.is_empty() { Ok(mapped) } else { Err(missing) }
    }
}

/// An import on its way through its workflow, which the workflow, its jobs and its callback carry:
/// `#[halogen::resource]` starts it through [`ResourceImports::queue_import`](crate::ResourceImports::queue_import).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedImport {
    id: String,
    resource: String,
    owner: String,
    headers: Vec<String>,
    mapping: Vec<(String, usize)>,
    rows: u64,
    chunk_size: u64,
    /// The disk that holds the rows and the failures, or the default disk.
    disk: Option<String>,
    /// The panel and the tenant of the request that asked for the import, which its workflow and its
    /// jobs enter.
    #[serde(default)]
    workplace: Workplace,
    /// The relation manager whose records it writes, of a record of `resource`, for a manager's.
    #[serde(default)]
    manager: Option<Managed>,
    /// The database connection whose [`IMPORTED_ROWS_TABLE`] records the rows it wrote, or the
    /// default one: the connection of the model it writes.
    #[serde(default)]
    connection: Option<String>,
}

/// A row that the import didn't write, and why.
#[derive(Debug, Serialize, Deserialize)]
struct Failure {
    row: Vec<String>,
    error: String,
}

impl QueuedImport {
    /// Keeps `rows`, the file's rows after its header, for the jobs of `user`'s import into the
    /// resource `resource`, on the import's file disk, or else on `files_disk`, the panel's, in a file
    /// for each chunk of them. `mapping` names the cell of a row that each of the import's columns
    /// reads. The import runs under the panel and the tenant of the current request.
    pub async fn store<U: Authenticatable>(
        resource: &str,
        user: &U,
        importer: &Importer,
        files_disk: Option<&str>,
        headers: Vec<String>,
        mapping: Vec<(String, usize)>,
        rows: Vec<Vec<String>>,
    ) -> laravel::Result<Self> {
        Self::new(
            resource,
            user,
            importer,
            files_disk,
            headers,
            mapping,
            rows.len() as u64,
        )
        .keep(rows)
        .await
    }

    /// The import of `rows` rows, before [`keep`](Self::keep) stores them, as [`store`](Self::store)
    /// describes it.
    pub(crate) fn new<U: Authenticatable>(
        resource: &str,
        user: &U,
        importer: &Importer,
        files_disk: Option<&str>,
        headers: Vec<String>,
        mapping: Vec<(String, usize)>,
        rows: u64,
    ) -> Self {
        Self {
            id: laravel::str::ulid().to_string(),
            resource: resource.to_owned(),
            owner: owner(user),
            headers,
            mapping,
            rows,
            chunk_size: importer.chunk_size,
            disk: importer.file_disk().or(files_disk).map(str::to_owned),
            workplace: Workplace::current(),
            manager: None,
            connection: None,
        }
    }

    /// The import into the records of the relation manager `manager` of a record of its resource,
    /// which records its rows on `connection`, or the default one.
    pub(crate) fn within(self, manager: Option<Managed>, connection: Option<&str>) -> Self {
        Self {
            manager,
            connection: connection.map(str::to_owned),
            ..self
        }
    }

    /// Keeps `rows` on the import's disk, a file for each chunk of them.
    pub(crate) async fn keep(self, rows: Vec<Vec<String>>) -> laravel::Result<Self> {
        let disk = self.disk()?;
        let size = usize::try_from(self.chunk_size).unwrap_or(usize::MAX);
        for (chunk, rows) in (0..).zip(rows.chunks(size)) {
            disk.put(&self.input_path(chunk), serde_json::to_vec(rows)?).await?;
        }
        Ok(self)
    }

    /// How many jobs write the rows.
    pub fn chunks(&self) -> u64 {
        self.rows.div_ceil(self.chunk_size)
    }

    /// The name of each of the import's batches, `halogen.import.{resource}`, or
    /// `halogen.import.{resource}.{relation}` for a relation manager's, which `halogen::testing`
    /// asserts on.
    pub fn batch_name(&self) -> String {
        match &self.manager {
            Some(manager) => format!("halogen.import.{}.{}", self.resource, manager.relation),
            None => format!("halogen.import.{}", self.resource),
        }
    }

    /// What the import's files are kept and reached under: the resource's slug, or a relation
    /// manager's path under its owner record.
    fn place(&self) -> String {
        export::place(&self.resource, self.manager.as_ref())
    }

    /// Writes the rows of the job `chunk` as `user` for the workflow's run `run`, once the panel's
    /// access rule, the user's membership of the tenant and the policy's import ability let them in,
    /// and keeps those that fail for the
    /// finish. A row that an earlier try of the chunk wrote is skipped, and a cancelled run writes
    /// nothing more.
    pub async fn run_chunk<U: PanelUser>(&self, run: RunId, user: &U, chunk: u64) -> laravel::Result<()> {
        if workflow::is_cancelled(run).await? {
            return Ok(());
        }
        let panel = self.workplace.authorize(user).await?;
        let resource = reach(&panel, user, &self.resource, self.manager.as_ref()).await?;
        let resource: &dyn Resource<U> = &*resource;
        let imports = resource.imports().ok_or_else(|| laravel::abort(404))?;
        let importer = imports.importer().ok_or_else(|| laravel::abort(404))?;
        if !resource.authorization().can(user, ResourceAbility::Import).await? {
            return Err(laravel::abort(403));
        }
        let related = panel.related_resources(resource);
        let disk = self.disk()?;
        let rows: Vec<Vec<String>> = disk.json(&self.input_path(chunk)).await?;
        let first = chunk * self.chunk_size;
        let lines = first..first + rows.len() as u64;
        let written = imports.imported_lines(&self.id, lines.clone()).await?;
        let mut failures = Vec::new();
        for (line, row) in lines.clone().zip(rows) {
            if written.contains(&line) {
                continue;
            }
            let row = Row {
                headers: &self.headers,
                mapping: &self.mapping,
                cells: &row,
            };
            let imported = ImportedRow { import: &self.id, line };
            let written = crate::macro_support::boxed(|| {
                write_row(&panel, resource, importer, &related, user, &row, Some(imported))
            })
            .await;
            if let Err(error) = written {
                failures.push(Failure {
                    error: reason(&panel, &error),
                    row: row.cells.to_vec(),
                });
            }
        }
        disk.put(&self.failures_path(chunk), serde_json::to_vec(&failures)?)
            .await?;
        // After the failures' file, which marks the chunk done, so that a chunk that runs again after
        // a stop counts its rows once at most.
        let done = i64::try_from(lines.end - lines.start).unwrap_or(i64::MAX);
        laravel::cache::increment_or_add(&progress_key(&self.id), done, PROGRESS_LIFETIME).await?;
        crate::action::queued::progressed(&panel, user, &self.id).await;
        Ok(())
    }

    /// Writes the file of the rows that failed, and returns the notification that tells `user`, who
    /// asked for the import, how it went. The jobs' rows stay until the run, once it has sent the
    /// notification, [discards](Self::discard) them.
    pub async fn finish<U: PanelUser>(&self, user: &U) -> laravel::Result<Notification> {
        self.workplace.enter();
        let panel = crate::panel::current::<U>().await?;
        let disk = self.disk()?;
        let mut failures = Vec::new();
        for chunk in 0..self.chunks() {
            let chunk: Vec<Failure> = disk.json(&self.failures_path(chunk)).await?;
            failures.extend(chunk);
        }
        let failed = failures.len();
        let written = usize::try_from(self.rows).unwrap_or(usize::MAX) - failed;
        let mut body = panel.trans_choice("imports.completed.body", written);
        let mut notification = Notification::new(panel.trans("imports.completed.title", &[]));
        if failed > 0 {
            let resource = reach(&panel, user, &self.resource, self.manager.as_ref()).await?;
            let importer = resource
                .imports()
                .and_then(|imports| imports.importer())
                .ok_or_else(|| laravel::abort(404))?;
            disk.put(&self.failures_file(), self.failures_csv(&panel, importer, failures))
                .await?;
            body = format!("{body} {}", panel.trans_choice("imports.completed.failed", failed));
            let url = panel.url(&format!("/{}/imports/{}/failures", self.place(), self.id));
            notification = notification.status(Status::Warning).actions([NotificationAction::new(
                panel.trans("imports.completed.download_failures", &[]),
            )
            .url(url)
            .open_url_in_new_tab()
            .mark_as_read()]);
        } else {
            notification = notification.status(Status::Success);
        }
        Ok(notification.body(body))
    }

    /// The notification that tells the user who asked for the import that it stopped. The rows
    /// written before it stopped stay written, and the import's files and the record of its rows
    /// stay, so that `workflow:retry` resumes it, until `halogen:prune` deletes them.
    pub async fn fail<U: PanelUser>(&self) -> laravel::Result<Notification> {
        self.workplace.enter();
        let panel = crate::panel::current::<U>().await?;
        Ok(Notification::new(panel.trans("imports.failed.title", &[]))
            .body(panel.trans("imports.failed.body", &[]))
            .status(Status::Danger))
    }

    /// The CSV file of the failed rows: the file's columns, then why each failed, every cell kept
    /// from running as a formula, and the cells of `importer`'s [`sensitive`](ImportColumn::sensitive)
    /// columns left blank.
    fn failures_csv<U: PanelUser>(&self, panel: &AnyPanel<U>, importer: &Importer, failures: Vec<Failure>) -> String {
        let hidden = importer.sensitive_cells(&self.mapping);
        let error = panel.trans("imports.failures.error", &[]);
        let header = self.headers.iter().map(String::as_str).chain([error.as_str()]);
        let mut file = format!(
            "{}{}",
            export::csv::BOM,
            export::csv::line(header.map(|cell| (cell.into(), true)))
        );
        for failure in &failures {
            let mut cells: Vec<Cow<'_, str>> = (0..)
                .zip(&failure.row)
                .map(|(index, cell)| if hidden.contains(&index) { "" } else { cell.as_str() }.into())
                .collect();
            cells.resize(self.headers.len(), Cow::Borrowed(""));
            cells.push(failure.error.as_str().into());
            file.push_str(&export::csv::line(cells.into_iter().map(|cell| (cell, true))));
        }
        file
    }

    fn disk(&self) -> laravel::Result<Disk> {
        disk(self.disk.as_deref())
    }

    fn input_path(&self, chunk: u64) -> String {
        format!("{}/{chunk:06}.json", self.work_directory())
    }

    fn failures_path(&self, chunk: u64) -> String {
        format!("{}/{chunk:06}-failures.json", self.work_directory())
    }

    fn work_directory(&self) -> String {
        work_directory(
            &export::workplace_owner(&self.owner, &self.workplace),
            &self.place(),
            &self.id,
        )
    }

    fn failures_file(&self) -> String {
        file_path(
            &export::workplace_owner(&self.owner, &self.workplace),
            &self.place(),
            &failures_name(&self.id),
        )
    }
}

/// How long the count of an import's rows that its jobs went through stays in the cache.
const PROGRESS_LIFETIME: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

/// The cache key of the count of the rows of the import `id` that its jobs went through.
fn progress_key(id: &str) -> String {
    format!("halogen.import-progress.{id}")
}

/// How far the import `id` of `rows` rows has gone, from 0 to 100, as its jobs count the rows they
/// went through, and the status of its workflow's run `run`: none once the run is gone.
pub(crate) async fn progress(
    id: &str,
    run: RunId,
    rows: u64,
) -> laravel::Result<Option<(u8, laravel::workflow::Status)>> {
    let Some(info) = laravel::workflow::find(run).await? else {
        return Ok(None);
    };
    let status = info.status();
    let done: i64 = laravel::cache::get(&progress_key(id)).await?.unwrap_or_default();
    let progress = match status {
        laravel::workflow::Status::Completed => 100,
        _ => (u64::try_from(done).unwrap_or_default().saturating_mul(100) / rows.max(1)).min(100),
    };
    Ok(Some((u8::try_from(progress).unwrap_or(100), status)))
}

/// A row of an import's file: its cells, the file's headers, and which cell each of the import's
/// columns reads, by the column's name.
pub(crate) struct Row<'a> {
    pub(crate) headers: &'a [String],
    pub(crate) mapping: &'a [(String, usize)],
    pub(crate) cells: &'a [String],
}

/// Writes `row` as `user` through `resource`'s form, as a job of the import does: each column's
/// cell decoded as its field writes it, and a relationship column's looked up among `user`'s
/// records of the related resource. A row of a queued import is `imported`, which the write records.
pub(crate) async fn write_row<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    importer: &Importer,
    related: &[(&str, &dyn Resource<U>)],
    user: &U,
    row: &Row<'_>,
    imported: Option<ImportedRow<'_>>,
) -> laravel::Result<()> {
    let mut input = Map::new();
    for (name, index) in row.mapping {
        let column = importer
            .column(name)
            .ok_or_else(|| laravel::Error::msg(format!("the import has no `{name}` column")))?;
        let cell = row.cells.get(*index).map_or("", String::as_str);
        let mut value = column.value(cell);
        if value.is_null() && column.ignores_blank_state {
            continue;
        }
        if let Some(title) = column.related
            && !value.is_null()
        {
            let (_, resource) = related
                .iter()
                .find(|(key, _)| *key == column.name)
                .ok_or_else(|| laravel::Error::msg(format!("the panel has no resource for `{name}`")))?;
            let mut found = resource.reads().find_key(user, title, value).await?;
            if let (None, Some(fallback)) = (&found, &column.fallback) {
                found = resource
                    .reads()
                    .find_key(user, title, Value::String(fallback.clone()))
                    .await?;
            }
            value = found.ok_or_else(|| {
                let header = row.headers.get(*index).map_or(column.name, String::as_str);
                InvalidInput::new().with(
                    column.name,
                    panel.trans("imports.row.no_match", &[("column", &header), ("value", &cell.trim())]),
                )
            })?;
        }
        input.insert(name.clone(), value);
    }
    let written = resource
        .imports()
        .ok_or_else(|| laravel::abort(404))?
        .import_row(user, input, related, imported)
        .await?;
    if !written {
        let message = panel.trans("imports.row.no_record", &[]);
        return Err(InvalidInput::new()
            .with(importer.resolve.unwrap_or_default(), message)
            .into());
    }
    Ok(())
}

/// The name of the file of the failed rows of the import `id`.
pub(crate) fn failures_name(id: &str) -> String {
    format!("{id}-failures.csv")
}

/// Why a row wasn't written, as the failures' file says it: the messages of the fields that failed
/// validation, a client error's message, or for a server error, which may hold what the user mustn't
/// see, that the row failed.
pub(crate) fn reason<U: PanelUser>(panel: &AnyPanel<U>, error: &laravel::Error) -> String {
    if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
        let messages: Map<String, Value> = match serde_json::to_value(invalid) {
            Ok(Value::Object(messages)) => messages,
            _ => Map::new(),
        };
        let messages = messages
            .values()
            .filter_map(Value::as_array)
            .flatten()
            .filter_map(Value::as_str);
        return messages.collect::<Vec<_>>().join(" ");
    }
    // A policy's denial says why, and a bare `abort(403)` only its status's reason.
    let status = error.status();
    let message = error.to_string();
    match status.as_u16() {
        404 => panel.trans("imports.row.not_found", &[]),
        403 if status.canonical_reason() == Some(message.as_str()) => panel.trans("imports.row.forbidden", &[]),
        400..500 => message,
        _ => panel.trans("imports.row.failed", &[]),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::TextInput;
    use crate::model_column::fixtures::Post;

    fn action() -> ImportAction<Post> {
        ImportAction::new().columns([
            ImportColumn::new(Post::TITLE).required_mapping(),
            ImportColumn::new(Post::VIEWS).label("Reads"),
        ])
    }

    fn headers(headers: &[&str]) -> Vec<String> {
        headers.iter().map(|header| (*header).to_owned()).collect()
    }

    #[test]
    fn a_column_reads_the_header_that_the_mapping_names_or_that_matches_its_label() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE), TextInput::new(Post::VIEWS)));
        let action = action();
        let labels = action.to_schema(&form);
        let importer = action.importer();
        let file = headers(&["Reads", "Headline", "TITLE"]);
        assert_eq!(
            importer.map(&file, &Map::new(), &labels),
            Ok(vec![("title".into(), 2), ("views".into(), 0)])
        );
        let mapping = json!({ "title": "Headline", "views": null });
        let Value::Object(mapping) = mapping else {
            unreachable!()
        };
        assert_eq!(importer.map(&file, &mapping, &labels), Ok(vec![("title".into(), 1)]));
        assert_eq!(
            importer.map(&headers(&["Reads"]), &Map::new(), &labels),
            Err(vec!["title"])
        );
    }

    #[test]
    fn the_import_checks_its_columns_against_the_form() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE),));
        assert!(action().check(&form).unwrap_err().to_string().contains("`views`"));
        let both = Form::<Post>::new().components((TextInput::new(Post::TITLE), TextInput::new(Post::VIEWS)));
        assert_eq!(action().check(&both), Ok(()));
        assert!(
            action()
                .resolve_record(Post::PUBLISHED)
                .check(&both)
                .unwrap_err()
                .to_string()
                .contains("`published`")
        );
        assert!(ImportAction::<Post>::new().check(&both).is_err());
        let fallback = ImportAction::<Post>::new().columns([ImportColumn::new(Post::TITLE).fallback("News")]);
        assert!(fallback.check(&both).unwrap_err().to_string().contains("fallback"));
        assert!(
            action()
                .update_only()
                .check(&both)
                .unwrap_err()
                .to_string()
                .contains("resolve_record")
        );
        assert_eq!(action().update_only().resolve_record(Post::TITLE).check(&both), Ok(()));
    }

    #[test]
    fn a_file_reads_below_its_offset_within_the_imports_caps() {
        let action = action().header_offset(1).max_rows(2).max_bytes(64);
        let importer = action.importer();
        assert_eq!(
            importer.read(b"Partners' sheet\n\nTitle;Reads\nHello;5\n"),
            Ok((headers(&["Title", "Reads"]), vec![headers(&["Hello", "5"])]))
        );
        assert_eq!(importer.read(b"Sheet\nTitle\n"), Err(Refused::Empty));
        assert_eq!(importer.read(b"Sheet\nTitle\n1\n2\n3"), Err(Refused::TooManyRows));
        assert_eq!(importer.read(&[b'a'; 65]), Err(Refused::TooLarge));
        assert_eq!(importer.read(b"PK\x03\x04 not a workbook"), Err(Refused::Unreadable));
    }

    #[test]
    fn the_example_file_holds_the_labels_and_examples_as_text() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE), TextInput::new(Post::VIEWS)));
        let action = ImportAction::<Post>::new().columns([
            ImportColumn::new(Post::TITLE).example("@SUM(A1)"),
            ImportColumn::new(Post::VIEWS).label("Reads"),
        ]);
        assert_eq!(
            action.importer().example_csv(&action.to_schema(&form)),
            format!("{}Title,Reads\r\n'@SUM(A1),\r\n", export::csv::BOM)
        );
    }

    #[test]
    fn a_sensitive_columns_cells_are_found_where_the_mapping_reads_them() {
        let action = ImportAction::<Post>::new().columns([
            ImportColumn::new(Post::TITLE),
            ImportColumn::new(Post::VIEWS).sensitive(),
        ]);
        let mapping = [("title".to_owned(), 0), ("views".to_owned(), 2)];
        assert_eq!(action.importer().sensitive_cells(&mapping), [2]);
    }

    #[test]
    fn a_fill_is_the_value_that_its_field_sends() {
        let action = action().fill_on_create(Post::PUBLISHED, true);
        let mut input = Map::new();
        action.importer().fill(&mut input);
        assert_eq!(Value::Object(input), json!({ "published": true }));
        assert_eq!(action.importer().names(), ["title", "views", "published"]);
    }
}
