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

mod cell;
mod column;
pub(crate) mod csv;
mod sensitive;
pub(crate) mod workflow;
#[cfg(feature = "xlsx")]
mod xlsx;

use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use laravel::storage::Disk;
use laravel::str::Ulid;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub use crate::list_cell::split_list;
pub(crate) use cell::Cells;
use column::Column;
pub use column::ImportColumn;
use laravel::workflow::RunId;
pub use workflow::{BATCH_CHECK_MINUTES, BATCH_CHUNKS, DurableImport, IMPORTED_ROWS_TABLE, is_run};
pub(crate) use workflow::{ImportedRow, RECORD_LOCK_SECONDS, cancel, import_run, in_turn, list_key, record_lock};

use crate::action::Input;
use crate::broadcast::gathered;
use crate::dialog_options::{FromOptions, Options, OptionsForm};
use crate::events::ImportEnd;
use crate::export::{self, file_path, owner, work_directory};
use crate::form::{Field, FieldAccess, FormComponent, FormSpec, FormValue, IntoComponents, disk, translatable};
use crate::i18n::Label;
use crate::panel::AnyPanel;
use crate::relation_manager::{Managed, reach};
use crate::resource::ResourceAbility;
use crate::resource::engine::finders::{RecordNotLocked, SeveralRecords};
use crate::schema::{self, BuiltinActionName, Status};
use crate::workplace::Workplace;
use crate::{ModelColumn, Notification, NotificationAction, PanelUser, Resource};

/// The most rows a file may hold, unless [`ImportAction::max_rows`] sets another.
pub const MAX_ROWS: u64 = 10_000;

/// How many rows each job of an import writes, unless [`ImportAction::chunk_size`] sets another.
pub const CHUNK_SIZE: u64 = 100;

/// The most bytes a file may hold, unless [`ImportAction::max_bytes`] sets another: 20 MiB.
pub const MAX_BYTES: u64 = 20 << 20;

/// How many times its [`max_bytes`](ImportAction::max_bytes) a workbook's files may unpack to.
pub const MAX_UNPACKED_RATIO: u64 = 10;

/// The most columns a row of a file may hold.
pub(crate) const MAX_COLUMNS: usize = 200;

/// The most bytes a cell of a file may hold: 32 KiB.
pub(crate) const MAX_CELL_BYTES: usize = 32 << 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refused {
    Unreadable,
    TooLarge,
    #[cfg(feature = "xlsx")]
    TooLargeUnpacked,
    Empty,
    TooManyRows,
    TooManyColumns,
    CellTooLong(usize),
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Caps {
    pub(crate) rows: usize,
    pub(crate) columns: usize,
    pub(crate) cell_bytes: usize,
}

impl Caps {
    pub(crate) const NONE: Self = Self {
        rows: usize::MAX,
        columns: usize::MAX,
        cell_bytes: usize::MAX,
    };

    pub(crate) fn check_row(self, read: usize) -> Result<(), Refused> {
        if read >= self.rows {
            Err(Refused::TooManyRows)
        } else {
            Ok(())
        }
    }

    pub(crate) fn check_columns(self, count: usize) -> Result<(), Refused> {
        if count > self.columns {
            Err(Refused::TooManyColumns)
        } else {
            Ok(())
        }
    }

    pub(crate) fn check_cell(self, cell: &str, read: usize) -> Result<(), Refused> {
        if cell.len() > self.cell_bytes {
            Err(Refused::CellTooLong(read + 1))
        } else {
            Ok(())
        }
    }
}

/// Why an import can't run, which the panel reports as it boots, such as a column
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
/// most, or the first sheet of an Excel workbook (`.xlsx`) with the `xlsx` feature, which is on by
/// default. A CSV file is in UTF-8, in UTF-16, or else in Windows-1252 or its
/// [`csv_encoding`](Self::csv_encoding).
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
    csv_encoding: Option<String>,
    chunk_size: u64,
    resolve: Option<&'static str>,
    is_update_only: bool,
    fills: Map<String, Value>,
    option_fills: Vec<OptionFill>,
    options: Option<OptionsForm>,
    file_disk: Option<String>,
}

#[derive(Clone)]
struct OptionFill {
    name: &'static str,
    value: FromOptions<Value>,
}

impl std::fmt::Debug for OptionFill {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_tuple("OptionFill").field(&self.name).finish()
    }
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
                csv_encoding: None,
                chunk_size: CHUNK_SIZE,
                resolve: None,
                is_update_only: false,
                fills: Map::new(),
                option_fills: Vec::new(),
                options: None,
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

    /// Sets the encoding of a CSV file that isn't UTF-8 or UTF-16, by its name in the WHATWG Encoding
    /// Standard, as `"windows-1258"`. By default, such a file is in Windows-1252, as Excel saves one on
    /// a Western European Windows. The panel fails to boot for another name.
    pub fn csv_encoding(mut self, name: impl Into<String>) -> Self {
        self.importer.csv_encoding = Some(name.into().to_ascii_lowercase());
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

    /// Writes to `column`, as [`fill_on_create`](Self::fill_on_create) does, what `value` reads of the
    /// options that the user chose in the import's dialog (see [`options`](Self::options)). `column`
    /// may be an extra input of the resource's form too, which the write's hooks receive:
    ///
    /// ```ignore
    /// action.fill_on_create_with(SubscriberInput::send_confirmation, |options: &SignUpOptions| options.confirm)
    /// ```
    ///
    /// The panel fails to boot when the import collects other options.
    pub fn fill_on_create_with<C, I, V>(mut self, column: C, value: impl Fn(&I) -> V + Send + Sync + 'static) -> Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
        I: Input + Sync,
        V: Into<<C::Value as FormValue>::Input>,
    {
        self.importer.option_fills.push(OptionFill {
            name: column.name(),
            value: FromOptions::new(move |options: Arc<I>| <C::Value as FormValue>::encode(value(&options).into())),
        });
        self
    }

    /// Asks the user for options in the import's dialog, under the file's columns: `components` are
    /// the fields of the input `I`, as an action's modal takes them.
    /// [`fill_on_create_with`](Self::fill_on_create_with) and
    /// [`ImportColumn::cast_with_options`] read what the user chose.
    ///
    /// ```ignore
    /// action
    ///     .options::<SignUpOptions>([Toggle::new(SignUpOptions::confirm).label("Send the confirmation email")])
    ///     .fill_on_create_with(SubscriberInput::send_confirmation, |options: &SignUpOptions| options.confirm)
    /// ```
    ///
    /// # Panics
    ///
    /// When a field uploads files, or the fields can't be an action's modal's.
    #[track_caller]
    pub fn options<I: Input + Sync>(mut self, components: impl IntoComponents<dyn FormComponent<I>>) -> Self {
        self.importer.options = Some(OptionsForm::new("import", components));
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
}

impl<M: 'static> Default for ImportAction<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<ImportAction<M>> for Importer {
    fn from(import: ImportAction<M>) -> Self {
        import.importer
    }
}

impl Importer {
    pub(crate) fn is_update_only(&self) -> bool {
        self.is_update_only
    }

    /// Checks that the import can run, when the panel boots: it has columns, each column and each
    /// filled one is a field of `form` that writes its column, no column is imported twice, and the
    /// column that [`resolve_record`](ImportAction::resolve_record) looks records up by is imported.
    pub fn check(&self, form: &FormSpec) -> Result<(), CheckImportError> {
        if self.columns.is_empty() {
            return Err(CheckImportError(
                "the import has no columns: add them with `columns`".into(),
            ));
        }
        if let Some(name) = self.csv_encoding.as_deref()
            && csv::encoding(name).is_none()
        {
            return Err(CheckImportError(format!(
                "the import reads CSV files in `{name}`, which is no legacy encoding of the WHATWG Encoding Standard: \
                 give `csv_encoding` a name such as `windows-1250` or `shift_jis`"
            )));
        }
        let names = self.columns.iter().map(|column| (column.name, false));
        let fills = self.fills.keys().map(|name| (name.as_str(), true));
        let option_fills = self.option_fills.iter().map(|fill| (fill.name, true));
        for (name, takes_input) in names.chain(fills).chain(option_fills) {
            if !form
                .fields()
                .any(|field| field.name() == name && (takes_input || !field.is_extra_input()))
            {
                return Err(CheckImportError(format!(
                    "the import writes `{name}` through the form, which has no field for it: add one"
                )));
            }
            if form
                .fields()
                .any(|field| field.name() == name && field.related_value().is_some_and(|value| !value.imports()))
            {
                return Err(CheckImportError(format!(
                    "the import writes `{name}`, a related value that a plugin keeps in rows of its own and reads from \
                     no file's text: leave the column out of the import"
                )));
            }
        }
        let casts = self.columns.iter().filter_map(|column| {
            let problem = column.cast.as_ref()?.problem(self.options.as_ref())?;
            Some(format!("the import column `{}` {problem}", column.name))
        });
        let fills = self.option_fills.iter().filter_map(|fill| {
            let problem = fill.value.problem(self.options.as_ref())?;
            Some(format!("the import's fill of `{}` {problem}", fill.name))
        });
        if let Some(problem) = casts.chain(fills).next() {
            return Err(CheckImportError(problem));
        }
        for (index, column) in self.columns.iter().enumerate() {
            if self.columns[..index].iter().any(|other| other.name == column.name) {
                return Err(CheckImportError(format!(
                    "the import has two `{}` columns",
                    column.name
                )));
            }
        }
        if let Some(column) = self
            .columns
            .iter()
            .find(|column| column.fallback.is_some() && column.related.is_none())
        {
            return Err(CheckImportError(format!(
                "the import column `{}` has a fallback, which only a relationship column takes",
                column.name
            )));
        }
        if let Some(column) = self.columns.iter().find(|column| {
            column.is_list
                && column.related.is_some()
                && !form
                    .fields()
                    .any(|field| field.name() == column.name && field.relationship().is_some())
        }) {
            return Err(CheckImportError(format!(
                "the import links the records of `{}`, which the form's field doesn't choose: make it a \
                 `Select::belongs_to_many` or a `CheckboxList::belongs_to_many`",
                column.name
            )));
        }
        if self.is_update_only && self.resolve.is_none() {
            return Err(CheckImportError(
                "the import only updates records, which it finds by `resolve_record`: add it".into(),
            ));
        }
        if let Some(resolve) = self.resolve
            && self.column(resolve).is_none()
        {
            return Err(CheckImportError(format!(
                "the import resolves records by `{resolve}`, which it doesn't import: add an `ImportColumn` for it"
            )));
        }
        Ok(())
    }

    /// The import's schema, whose columns are labelled as their form fields unless they set a label.
    /// A translatable field's column is one for each of the panel's content locales, as `summary_vi`
    /// labelled "Summary (Vietnamese)", whose cells the row writes as the field's map. Its mapping is
    /// required in the first locale alone, which `required` asks for.
    pub fn to_schema(&self, form: &FormSpec) -> schema::Importer {
        let locales = translatable::current()
            .map(|locales| locales.available)
            .unwrap_or_default();
        let mut columns = Vec::new();
        for column in &self.columns {
            let field = form.fields().find(|field| field.name() == column.name);
            let label = column.label.as_ref().map_or_else(
                || field.map_or_else(|| column.name.into(), |field| field.label()),
                Label::text,
            );
            if !field.is_some_and(Field::is_translatable) {
                columns.push(schema::ImportColumn {
                    name: column.name.into(),
                    label,
                    required_mapping: column.required_mapping,
                    guesses: column.guesses.clone(),
                    example: column.example.clone(),
                });
                continue;
            }
            for (index, locale) in locales.iter().enumerate() {
                columns.push(schema::ImportColumn {
                    name: format!("{}_{}", column.name, locale.code),
                    label: format!("{label} ({})", locale.label),
                    required_mapping: column.required_mapping && index == 0,
                    guesses: Vec::new(),
                    example: column.example.clone().filter(|_| index == 0),
                });
            }
        }
        schema::Importer {
            columns,
            max_rows: self.max_rows,
            header_offset: self.header_offset as u64,
            csv_encoding: self.csv_encoding.clone(),
            options: self.options_form().map(|options| options.form().to_schema().components),
        }
    }

    pub(crate) fn options_form(&self) -> Option<&OptionsForm> {
        self.options.as_ref()
    }

    // The options among the valid `values`, if the import asks for any.
    pub(crate) fn decode_options(&self, values: &Map<String, Value>) -> laravel::Result<Option<Options>> {
        self.options.as_ref().map(|form| form.decode(values)).transpose()
    }

    /// The column that a row's record is looked up by, when the import updates records.
    pub(crate) fn resolve_column(&self) -> Option<&'static str> {
        self.resolve
    }

    /// Adds the values that a row which creates a record fills in to `input`.
    pub fn fill(&self, input: &mut Map<String, Value>) {
        input.extend(self.fills.iter().map(|(name, value)| (name.clone(), value.clone())));
    }

    fn chosen_fills(&self, options: Option<&Options>) -> Map<String, Value> {
        let Some(options) = options else {
            return Map::new();
        };
        let fills = self.option_fills.iter();
        fills
            .map(|fill| (fill.name.to_owned(), fill.value.of(options)))
            .collect()
    }

    /// The most rows a file may hold.
    pub fn max_rows(&self) -> u64 {
        self.max_rows
    }

    /// The most bytes a file may hold.
    pub fn max_bytes(&self) -> u64 {
        self.max_bytes
    }

    // A workbook is a ZIP archive, whose first bytes no CSV file starts with, so the file's bytes rather than its name
    // tell them apart.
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
            false => {
                let encoding = self.csv_encoding.as_deref().and_then(csv::encoding);
                csv::read(bytes, encoding, self.header_offset, caps)?
            }
        };
        let mut rows = rows.into_iter().skip(self.header_offset);
        let headers = rows.next().ok_or(Refused::Empty)?;
        let rows: Vec<_> = rows.collect();
        if rows.is_empty() {
            return Err(Refused::Empty);
        }
        Ok((headers, rows))
    }

    pub(crate) fn example_csv(&self, labels: &schema::Importer) -> String {
        let header = labels.columns.iter().map(|column| (column.label.as_str().into(), true));
        let examples = labels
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

    // The column that `name` maps, and the content locale that it names after the column's, as `summary_vi`.
    fn column_of<'a>(&self, name: &'a str) -> Option<(&Column, Option<&'a str>)> {
        if let Some(column) = self.column(name) {
            return Some((column, None));
        }
        self.columns.iter().find_map(|column| {
            let locale = name.strip_prefix(column.name)?.strip_prefix('_')?;
            Some((column, Some(locale)))
        })
    }

    // The columns that the file of the failed rows repeats: no sensitive one, nor the `error` of a file of failed rows
    // that came back.
    fn repeated_columns(&self, headers: &[String], mapping: &[(String, usize)], error: &str) -> Vec<usize> {
        let is_sensitive = |name: &str| self.column_of(name).is_some_and(|(column, _)| column.is_sensitive);
        (0..headers.len())
            .filter(|index| {
                let mut readers = mapping.iter().filter(|(_, read)| read == index).peekable();
                let is_read = readers.peek().is_some();
                (is_read || headers[*index].trim() != error) && !readers.any(|(name, _)| is_sensitive(name))
            })
            .collect()
    }

    // Each of `labels`' columns, the import's schema, reads the header that the mapping names, or else the first that is
    // its name, one of its guesses or its label.
    pub(crate) fn map(
        &self,
        headers: &[String],
        mapping: &Map<String, Value>,
        labels: &schema::Importer,
    ) -> Result<Vec<(String, usize)>, Vec<Unmapped>> {
        let position = |header: &str| headers.iter().position(|candidate| candidate.trim() == header.trim());
        let folded: Vec<String> = headers.iter().map(|header| header.trim().to_lowercase()).collect();
        let guess = |column: &schema::ImportColumn| {
            let guesses = [&column.name, &column.label].into_iter().chain(&column.guesses);
            let guesses: Vec<String> = guesses.map(|guess| guess.trim().to_lowercase()).collect();
            folded.iter().position(|header| guesses.contains(header))
        };
        let is_repeated = |header: &str| headers.iter().filter(|other| other.trim() == header).count() > 1;
        let mut mapped = Vec::new();
        let mut unmapped = Vec::new();
        for column in labels
            .columns
            .iter()
            .filter(|column| self.column_of(&column.name).is_some())
        {
            let index = match mapping.get(&column.name) {
                Some(Value::String(header)) if !header.trim().is_empty() => position(header),
                Some(_) => None,
                None => guess(column),
            };
            match index.map(|index| (index, headers[index].trim())) {
                Some((_, header)) if is_repeated(header) => unmapped.push(Unmapped {
                    column: column.name.clone(),
                    label: column.label.clone(),
                    repeated: Some(header.to_owned()),
                }),
                Some((index, _)) => mapped.push((column.name.clone(), index)),
                None if column.required_mapping => unmapped.push(Unmapped {
                    column: column.name.clone(),
                    label: column.label.clone(),
                    repeated: None,
                }),
                None => {}
            }
        }
        if unmapped.is_empty() { Ok(mapped) } else { Err(unmapped) }
    }
}

// A column that no header of the file maps, or one that the file has twice.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Unmapped {
    column: String,
    label: String,
    repeated: Option<String>,
}

pub(crate) fn refused_mapping<U: PanelUser>(panel: &AnyPanel<U>, unmapped: Vec<Unmapped>) -> InvalidInput {
    let mut errors = InvalidInput::new();
    for Unmapped {
        column,
        label,
        repeated,
    } in unmapped
    {
        let message = match repeated {
            Some(header) => panel.trans("imports.mapping.repeated", &[("header", &header)]),
            None => panel.trans("imports.mapping.required", &[("column", &label)]),
        };
        errors.add(format!("mapping.{column}"), message);
    }
    errors
}

/// An import on its way through its workflow, which the workflow, its jobs and its callback carry:
/// `#[halogen::resource]` starts it through [`ResourceImports::queue_import`](crate::resource::ResourceImports::queue_import).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedImport {
    id: String,
    resource: String,
    owner: String,
    headers: Vec<String>,
    mapping: Vec<(String, usize)>,
    rows: u64,
    chunk_size: u64,
    disk: Option<String>,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    options: Map<String, Value>,
    #[serde(default)]
    workplace: Workplace,
    #[serde(default)]
    manager: Option<Managed>,
    #[serde(default)]
    connection: Option<String>,
}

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
            options: Map::new(),
            workplace: Workplace::current(),
            manager: None,
            connection: None,
        }
    }

    pub(crate) fn within(self, manager: Option<Managed>, connection: Option<&str>) -> Self {
        Self {
            manager,
            connection: connection.map(str::to_owned),
            ..self
        }
    }

    // `options` are the valid values of the import's options.
    pub(crate) fn choosing(self, options: Map<String, Value>) -> Self {
        Self { options, ..self }
    }

    pub(crate) async fn keep(self, rows: Vec<Vec<String>>) -> laravel::Result<Self> {
        let disk = self.disk()?;
        let size = usize::try_from(self.chunk_size).unwrap_or(usize::MAX);
        for (chunk, rows) in (0..).zip(rows.chunks(size)) {
            disk.put(&self.input_path(chunk), serde_json::to_vec(rows)?).await?;
        }
        self.remember().await?;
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
        export::batch_name("import", &self.resource, self.manager.as_ref(), None)
    }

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
        let resource = reach(
            &panel,
            user,
            &self.resource,
            self.manager.as_ref(),
            BuiltinActionName::Import.as_str(),
        )
        .await?;
        let resource: &dyn Resource<U> = &*resource;
        let imports = resource.imports().ok_or_else(|| laravel::abort(404))?;
        let importer = imports.importer().ok_or_else(|| laravel::abort(404))?;
        if !resource.authorization().can(user, ResourceAbility::Import).await? {
            return Err(laravel::abort(403));
        }
        let related = panel.related_resources(resource);
        let options = importer.decode_options(&self.options)?;
        let reads = Cells::of(resource.schema().form_schema_for(&FieldAccess::default()));
        let disk = self.disk()?;
        let rows: Vec<Vec<String>> = disk.json(&self.input_path(chunk)).await?;
        let first = chunk * self.chunk_size;
        let lines = first..first + rows.len() as u64;
        let written = imports.imported_lines(&self.id, lines.clone()).await?;
        let mut failures = Vec::new();
        let stopped = gathered(Box::pin(async {
            for (line, row) in lines.clone().zip(rows) {
                if written.contains(&line) {
                    continue;
                }
                let row = Row {
                    headers: &self.headers,
                    mapping: &self.mapping,
                    cells: &row,
                    reads: &reads,
                    options: options.as_ref(),
                };
                let imported = ImportedRow { import: &self.id, line };
                let written = crate::macro_support::boxed(|| {
                    write_row(&panel, resource, importer, &related, user, &row, Some(imported))
                })
                .await;
                if let Err(error) = written {
                    if is_transient(&error) {
                        return Err(error);
                    }
                    failures.push(Failure {
                        error: row_reason(&panel, importer, &row, &error),
                        row: row.cells.to_vec(),
                    });
                    laravel::report(error);
                }
            }
            Ok(())
        }))
        .await;
        stopped?;
        disk.put(&self.failures_path(chunk), serde_json::to_vec(&failures)?)
            .await?;
        // After the failures' file, which marks the chunk done, so that a chunk that runs again after
        // a stop counts its rows once at most.
        let done = i64::try_from(lines.end - lines.start).unwrap_or(i64::MAX);
        laravel::cache::increment_or_add(&progress_key(&self.id), done, PROGRESS_LIFETIME).await?;
        crate::action::followed::progressed(&panel, &self.owner, &self.id).await;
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
            let resource = reach(
                &panel,
                user,
                &self.resource,
                self.manager.as_ref(),
                BuiltinActionName::Import.as_str(),
            )
            .await?;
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

    /// The notification that tells the user who asked for the import, that it stopped. The rows
    /// written before it stopped stay written, and the import's files and the record of its rows
    /// stay until `halogen:prune` deletes them, so that "Try again" resumes it while they are kept.
    pub async fn fail<U: PanelUser>(&self) -> laravel::Result<Notification> {
        self.tell_end::<U>(ImportEnd::Failed).await;
        let panel = crate::panel::current::<U>().await?;
        let notification = Notification::new(panel.trans("imports.failed.title", &[]))
            .body(panel.trans("imports.failed.body", &[]))
            .status(Status::Danger);
        if self.disk()?.missing(&self.input_path(0)).await? {
            return Ok(notification);
        }
        let retry = NotificationAction::new(panel.trans("imports.failed.retry", &[]))
            .run_url(panel.url(&retry_path(&self.place(), &self.id)))
            .mark_as_read()
            .close();
        Ok(notification.actions([retry]))
    }

    // A chunk that a cancelled or failed run left has no file of its failures.
    async fn refused(&self) -> laravel::Result<u64> {
        let disk = self.disk()?;
        let mut refused = 0;
        for chunk in 0..self.chunks() {
            let path = self.failures_path(chunk);
            if !disk.missing(&path).await? {
                refused += disk.json::<Vec<Failure>>(&path).await?.len() as u64;
            }
        }
        Ok(refused)
    }

    fn owner_id(&self) -> Value {
        export::owner_id(&self.owner)
    }

    fn failures_csv<U: PanelUser>(&self, panel: &AnyPanel<U>, importer: &Importer, failures: Vec<Failure>) -> String {
        let error = panel.trans("imports.failures.error", &[]);
        let columns = importer.repeated_columns(&self.headers, &self.mapping, &error);
        let line = |row: &[String], error: &str| {
            let cells = columns.iter().map(|index| row.get(*index).map_or("", String::as_str));
            export::csv::line(cells.chain([error]).map(|cell| (cell.into(), true)))
        };
        let mut file = format!("{}{}", export::csv::BOM, line(&self.headers, &error));
        for failure in &failures {
            file.push_str(&line(&failure.row, &failure.error));
        }
        file
    }

    fn disk(&self) -> laravel::Result<Disk> {
        disk(self.disk.as_deref())
    }

    fn input_path(&self, chunk: u64) -> String {
        chunk_path(&self.work_directory(), chunk)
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

// A POST, since `PreventRequestForgery` lets every `GET` through.
pub(crate) fn retry_path(place: &str, id: &str) -> String {
    format!("/{place}/imports/retry/{id}")
}

/// The directory of the files of `owner`'s import `id` at `place`, under the request's panel and
/// tenant.
pub(crate) fn work_of(owner: &str, place: &str, id: &str) -> String {
    work_directory(&export::workplace_owner(owner, &Workplace::current()), place, id)
}

/// Whether the import whose files are in `work` keeps the rows of its file, which its retry resumes
/// from.
pub(crate) async fn is_kept(disk_name: Option<&str>, work: &str) -> laravel::Result<bool> {
    disk(disk_name)?.exists(&chunk_path(work, 0)).await
}

fn chunk_path(work: &str, chunk: u64) -> String {
    format!("{work}/{chunk:06}.json")
}

// The ID of the import whose work file is at `path`, as its path spells it, and when it started, in milliseconds since the
// epoch. An export's work files have other extensions.
pub(crate) fn import_of(path: &str) -> Option<(&str, u64)> {
    let (directory, _) = path.strip_suffix(".json")?.rsplit_once('/')?;
    let id = directory.rsplit('/').next()?;
    Some((id, id.parse::<Ulid>().ok()?.timestamp_ms()))
}

const PROGRESS_LIFETIME: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

fn progress_key(id: &str) -> String {
    format!("halogen.import-progress.{id}")
}

// The share of the import's `rows` that its jobs have read, from 0 to 100.
pub(crate) async fn progress(id: &str, rows: u64) -> laravel::Result<u8> {
    let done: i64 = laravel::cache::get(&progress_key(id)).await?.unwrap_or_default();
    let progress = u64::try_from(done).unwrap_or_default().saturating_mul(100) / rows.max(1);
    Ok(u8::try_from(progress).unwrap_or(100).min(100))
}

pub(crate) struct Row<'a> {
    pub(crate) headers: &'a [String],
    pub(crate) mapping: &'a [(String, usize)],
    pub(crate) cells: &'a [String],
    pub(crate) reads: &'a Cells,
    pub(crate) options: Option<&'a Options>,
}

struct RelatedTitles<'a, U> {
    panel: &'a AnyPanel<U>,
    related: &'a [(&'a str, &'a dyn Resource<U>)],
    user: &'a U,
    column: &'a Column,
    header: &'a str,
}

impl<U: PanelUser> RelatedTitles<'_, U> {
    // The key of the record that `title` names, or the column's fallback.
    async fn find(&self, title: Value) -> laravel::Result<Value> {
        let name = self.column.name;
        let (_, resource) = self
            .related
            .iter()
            .find(|(field, _)| *field == name)
            .ok_or_else(|| laravel::Error::msg(format!("the panel has no resource for `{name}`")))?;
        let refused = |key: &str, value: &Value| {
            let value = value.as_str().unwrap_or_default();
            InvalidInput::new().with(
                name,
                self.panel.trans(key, &[("column", &self.header), ("value", &value)]),
            )
        };
        let fallback = self.column.fallback.clone().map(Value::String);
        for named in [Some(title.clone()), fallback].into_iter().flatten() {
            let reads = resource.reads();
            match reads
                .find_key(self.user, self.column.related.unwrap_or_default(), named.clone())
                .await
            {
                Ok(Some(key)) => return Ok(key),
                Ok(None) => {}
                Err(error) if error.is::<SeveralRecords>() => {
                    return Err(refused("imports.row.several_match", &named).into());
                }
                Err(error) => return Err(error),
            }
        }
        Err(refused("imports.row.no_match", &title).into())
    }
}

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
    let fields = resource.schema().form_fields();
    for (name, index) in row.mapping {
        let (column, locale) = importer
            .column_of(name)
            .ok_or_else(|| laravel::Error::msg(format!("the import has no `{name}` column")))?;
        let cell = row.cells.get(*index).map_or("", String::as_str);
        // A translatable field's locales gather into its map, which the form's write takes as an edit's: the locales
        // that the file leaves out keep their values.
        if let Some(locale) = locale {
            let value = column.text(cell, row.options);
            if value.is_null() && column.ignores_blank_state {
                continue;
            }
            if let Value::Object(locales) = input.entry(column.name).or_insert_with(|| Value::Object(Map::new())) {
                locales.insert(locale.to_owned(), value);
            }
            continue;
        }
        // A plugin's related value reads its own cell, as its field takes it.
        let kept = fields
            .iter()
            .find(|field| field.name() == name)
            .and_then(|field| field.related_value());
        if let Some(kept) = kept {
            if !(cell.trim().is_empty() && column.ignores_blank_state) {
                input.insert(name.clone(), kept.import(cell, user).await?);
            }
            continue;
        }
        let header = row.headers.get(*index).map_or(column.name, String::as_str);
        let mut value = column
            .value(cell, row.options, row.reads)
            .map_err(|refusal| refusal.invalid(panel, column.name, header))?;
        if value.is_null() && column.ignores_blank_state {
            continue;
        }
        if column.related.is_some() {
            let titled = RelatedTitles {
                panel,
                related,
                user,
                column,
                header,
            };
            value = match value {
                Value::Null if column.is_list => Value::Array(Vec::new()),
                // The form refuses more than its field takes, before a query looks for each.
                Value::Array(titles)
                    if fields.iter().any(|field| {
                        field.name() == column.name
                            && field.max_items_for_processing().is_some_and(|max| titles.len() > max)
                    }) =>
                {
                    Value::Array(titles)
                }
                Value::Array(titles) => {
                    let mut found = Vec::new();
                    for title in titles {
                        let key = titled.find(title).await?;
                        if !found.contains(&key) {
                            found.push(key);
                        }
                    }
                    Value::Array(found)
                }
                Value::Null => Value::Null,
                title => titled.find(title).await?,
            };
        }
        input.insert(name.clone(), value);
    }
    let written = resource
        .imports()
        .ok_or_else(|| laravel::abort(404))?
        .import_row_filling(user, input, importer.chosen_fills(row.options), related, imported)
        .await;
    let refusal = match written {
        Ok(true) => return Ok(()),
        Ok(false) => "imports.row.no_record",
        Err(error) if error.is::<SeveralRecords>() => "imports.row.several_records",
        Err(error) => return Err(error),
    };
    Err(InvalidInput::new()
        .with(importer.resolve.unwrap_or_default(), panel.trans(refusal, &[]))
        .into())
}

pub(crate) fn failures_name(id: &str) -> String {
    format!("{id}-failures.csv")
}

// Another try may write a row that failed so. Any other failure would meet it again.
fn is_transient(error: &laravel::Error) -> bool {
    use laravel::db::{DatabaseError, ErrorKind};

    let from_database = error.downcast_ref::<DatabaseError>().is_some_and(|error| match error {
        DatabaseError::Io(_) | DatabaseError::PoolTimedOut | DatabaseError::PoolClosed => true,
        DatabaseError::Database(server) => {
            matches!(
                server.kind,
                ErrorKind::Deadlock | ErrorKind::SerializationFailure | ErrorKind::Busy | ErrorKind::Locked
            ) || matches!(server.mysql_errno, Some(1020 | 1205))
                || server.code.as_deref() == Some("55P03")
        }
        _ => false,
    });
    from_database || laravel::db::is_lost_connection(error) || error.is::<RecordNotLocked>()
}

pub(crate) fn row_reason<U: PanelUser>(
    panel: &AnyPanel<U>,
    importer: &Importer,
    row: &Row<'_>,
    error: &laravel::Error,
) -> String {
    sensitive::conceal(reason(panel, error), importer, row)
}

// A server error may hold what the user mustn't see, so it says only that the row failed.
fn reason<U: PanelUser>(panel: &AnyPanel<U>, error: &laravel::Error) -> String {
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
    let message = laravel::errors::public_message(error);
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
    use crate::dialog_options::fixtures::{LOUD, Loudness, chosen};
    use crate::form::{DateTimePicker, Form, Select, TagsInput, TextInput, Toggle};
    use crate::model_column::fixtures::{Post, Tag};
    use crate::testing::FixtureUser;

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
        let labels = action.importer().to_schema(&form.spec);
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
            Err(vec![Unmapped {
                column: "title".into(),
                label: "Title".into(),
                repeated: None,
            }])
        );
    }

    #[test]
    fn a_header_maps_as_every_language_maps_it() {
        let vectors = include_str!("../../../../conformance/vectors/imports.json");
        let vectors: Value = serde_json::from_str(vectors).unwrap();
        for case in vectors["headers"].as_array().unwrap() {
            let (column, name) = (&case["column"], case["column"]["name"].as_str().unwrap());
            let importer = ImportAction::<Post>::new().columns([ImportColumn::new(Post::TITLE)]);
            let mut labels = schema::Importer::default();
            labels.columns.push(schema::ImportColumn {
                name: name.to_owned(),
                label: column["label"].as_str().unwrap().to_owned(),
                guesses: Vec::deserialize(&column["guesses"]).unwrap_or_default(),
                ..schema::ImportColumn::default()
            });
            let chosen = case.get("chosen").map(|header| (name.to_owned(), header.clone()));
            let header: Vec<String> = Vec::deserialize(&case["header"]).unwrap();
            let read = match importer.importer().map(&header, &chosen.into_iter().collect(), &labels) {
                Ok(mapped) => mapped.first().map_or(Value::Null, |(_, index)| json!(index)),
                Err(unmapped) if unmapped[0].repeated.is_some() => json!("repeated"),
                Err(_) => Value::Null,
            };
            assert_eq!(read, case["reads"], "{}", case["name"]);
        }
    }

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    // The content locales are the request's, which the panel's middleware gives it.
    #[laravel::test(app = application)]
    async fn a_translatable_column_reads_a_column_of_the_file_for_each_content_locale(_app: laravel::Application) {
        let locales = [("en", "English"), ("vi", "Vietnamese")].map(|(code, label)| translatable::ContentLocaleSpec {
            code: code.into(),
            label: label.into(),
        });
        translatable::share(&locales, None, None).await;
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            TextInput::new(Post::HEADLINE).translatable(),
        ));
        let action = ImportAction::<Post>::new().columns([
            ImportColumn::new(Post::TITLE),
            ImportColumn::new(Post::HEADLINE)
                .required_mapping()
                .example("Soft linen"),
        ]);
        let labels = action.importer().to_schema(&form.spec);
        let shown: Vec<(&str, &str, bool, Option<&str>)> = labels
            .columns
            .iter()
            .map(|column| {
                let example = column.example.as_deref();
                (
                    column.name.as_str(),
                    column.label.as_str(),
                    column.required_mapping,
                    example,
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("title", "Title", false, None),
                ("headline_en", "Headline (English)", true, Some("Soft linen")),
                ("headline_vi", "Headline (Vietnamese)", false, None),
            ]
        );
        let file = headers(&["Title", "Headline (Vietnamese)", "headline_en"]);
        let mapped = action.importer().map(&file, &Map::new(), &labels);
        assert_eq!(
            mapped,
            Ok(vec![
                ("title".into(), 0),
                ("headline_en".into(), 2),
                ("headline_vi".into(), 1)
            ])
        );
        assert_eq!(
            action.importer().map(&headers(&["Title"]), &Map::new(), &labels),
            Err(vec![Unmapped {
                column: "headline_en".into(),
                label: "Headline (English)".into(),
                repeated: None,
            }])
        );
        let (column, locale) = action.importer().column_of("headline_vi").unwrap();
        assert_eq!((column.name, locale), ("headline", Some("vi")));
        assert_eq!(column.text("  Vải lanh ", None), json!("Vải lanh"));
    }

    #[test]
    fn the_import_checks_its_columns_against_the_form() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE),));
        assert!(
            action()
                .importer()
                .check(&form.spec)
                .unwrap_err()
                .to_string()
                .contains("`views`")
        );
        let both = Form::<Post>::new().components((TextInput::new(Post::TITLE), TextInput::new(Post::VIEWS)));
        assert_eq!(action().importer().check(&both.spec), Ok(()));
        assert!(
            action()
                .resolve_record(Post::PUBLISHED)
                .importer()
                .check(&both.spec)
                .unwrap_err()
                .to_string()
                .contains("`published`")
        );
        assert!(ImportAction::<Post>::new().importer().check(&both.spec).is_err());
        assert_eq!(action().csv_encoding("Shift_JIS").importer().check(&both.spec), Ok(()));
        assert!(
            action()
                .csv_encoding("latin1")
                .importer()
                .check(&both.spec)
                .unwrap_err()
                .to_string()
                .contains("`latin1`")
        );
        let linked = ImportAction::<Post>::new().columns([ImportColumn::belongs_to_many(Post::tags, Tag::NAME)]);
        let typed = Form::<Post>::new().components((TagsInput::new(Post::TAGS),));
        let problem = linked.importer().check(&typed.spec).unwrap_err().to_string();
        assert!(problem.contains("`Select::belongs_to_many`"), "{problem}");
        let chosen = Form::<Post>::new().components((Select::belongs_to_many(Post::tags, Tag::NAME),));
        assert_eq!(linked.importer().check(&chosen.spec), Ok(()));
        let fallback = ImportAction::<Post>::new().columns([ImportColumn::new(Post::TITLE).fallback("News")]);
        assert!(
            fallback
                .importer()
                .check(&both.spec)
                .unwrap_err()
                .to_string()
                .contains("fallback")
        );
        assert!(
            action()
                .update_only()
                .importer()
                .check(&both.spec)
                .unwrap_err()
                .to_string()
                .contains("resolve_record")
        );
        assert_eq!(
            action()
                .update_only()
                .resolve_record(Post::TITLE)
                .importer()
                .check(&both.spec),
            Ok(())
        );
    }

    #[test]
    fn an_import_reads_the_options_that_the_user_chose() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE), TextInput::new(Post::BODY)));
        let action = ImportAction::<Post>::new()
            .columns([
                ImportColumn::new(Post::TITLE).cast_with_options(|cell, options: &Loudness| Some(options.of(cell)))
            ])
            .fill_on_create_with(Post::BODY, |options: &Loudness| options.of("a body"));
        assert!(
            action
                .importer()
                .check(&form.spec)
                .unwrap_err()
                .to_string()
                .contains("`options::<Loudness>`")
        );

        let action = action.options::<Loudness>((Toggle::new(LOUD),));
        let importer = action.importer();
        assert_eq!(importer.check(&form.spec), Ok(()));
        assert_eq!(
            importer.to_schema(&form.spec).options.map(|options| options.len()),
            Some(1)
        );
        let options = chosen(true);
        assert_eq!(importer.columns[0].text("Hello", Some(&options)), json!("HELLO"));
        let fills = Value::Object(importer.chosen_fills(Some(&options)));
        assert_eq!(fills, json!({ "body": "A BODY" }));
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
            action.importer().example_csv(&action.importer().to_schema(&form.spec)),
            format!("{}Title,Reads\r\n'@SUM(A1),\r\n", export::csv::BOM)
        );
    }

    #[test]
    fn the_file_of_failed_rows_leaves_out_a_sensitive_column_and_the_reasons_of_another() {
        let action = ImportAction::<Post>::new().columns([
            ImportColumn::new(Post::TITLE),
            ImportColumn::new(Post::VIEWS).sensitive(),
        ]);
        let headers = ["Title", "Notes", "Reads", " Error "].map(str::to_owned);
        let mapping = |title| [("title".to_owned(), title), ("views".to_owned(), 2)];
        let repeated = |title| action.importer().repeated_columns(&headers, &mapping(title), "Error");
        assert_eq!(repeated(0), [0, 1]);
        assert_eq!(repeated(3), [0, 1, 3], "the import reads the column");
    }

    #[test]
    fn the_reason_of_a_failed_row_leaves_out_what_a_sensitive_column_holds() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            TextInput::new(Post::VIEWS).money("USD").minor_units(),
            DateTimePicker::new(Post::PUBLISHED_AT),
        ));
        let reads = Cells::of(form.to_schema());
        let headers = ["Title", "Reads", "Published", "Tags"].map(str::to_owned);
        let mapping =
            [("title", 0), ("views", 1), ("published_at", 2), ("tags", 3)].map(|(name, at)| (name.to_owned(), at));
        let cells = ["Ann", " 12.50", "2026-12-07 16:05Z", "go, rust, \"c, d\""].map(str::to_owned);
        let row = Row {
            headers: &headers,
            mapping: &mapping,
            cells: &cells,
            reads: &reads,
            options: None,
        };
        let concealed = |is_sensitive: bool, reason: &str| {
            let hide = |column: ImportColumn<Post>| if is_sensitive { column.sensitive() } else { column };
            let action = ImportAction::<Post>::new().columns([
                ImportColumn::new(Post::TITLE),
                hide(ImportColumn::new(Post::VIEWS)),
                hide(ImportColumn::new(Post::PUBLISHED_AT)),
                hide(ImportColumn::new(Post::TAGS)),
            ]);
            sensitive::conceal(reason.to_owned(), action.importer(), &row)
        };
        for (reason, expected) in [
            (
                "\"12.50\" in the Reads column isn't an amount",
                "\"•••\" in the Reads column isn't an amount",
            ),
            ("It must be more than 12.50 USD.", "It must be more than •••."),
            (
                "It must be more than 1250, or 12.5.",
                "It must be more than •••, or •••.",
            ),
            ("c, d is taken.", "••• is taken."),
            ("2026-12-07 can't be picked.", "••• can't be picked."),
            (
                "rust is taken, and Ann keeps 112.50 rusty tags.",
                "••• is taken, and Ann keeps 112.50 rusty tags.",
            ),
        ] {
            assert_eq!(concealed(true, reason), expected);
            assert_eq!(concealed(false, reason), reason);
        }
    }

    #[test]
    fn a_fill_is_the_value_that_its_field_sends() {
        let action = action().fill_on_create(Post::PUBLISHED, true);
        let mut input = Map::new();
        action.importer().fill(&mut input);
        assert_eq!(Value::Object(input), json!({ "published": true }));
    }

    fn in_production() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("APP_DEBUG", "false")
            .create()
    }

    #[laravel::test(app = in_production)]
    async fn a_failed_row_tells_what_the_errors_author_wrote_for_the_user(_app: laravel::Application) {
        let panel = crate::Panel::new(crate::any_user::<FixtureUser>);
        let sold_out = laravel::abort_with(409, "Sold out").context("reserving stock for order 42");
        assert_eq!(reason(&panel, &sold_out), "Sold out");
        let denied = laravel::abort(403).context("reserving stock for order 42");
        assert_eq!(reason(&panel, &denied), panel.trans("imports.row.forbidden", &[]));
        let failed = laravel::Error::msg("the stock_levels table is locked");
        assert_eq!(reason(&panel, &failed), panel.trans("imports.row.failed", &[]));
    }
}
