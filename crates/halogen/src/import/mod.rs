//! A resource's records written from a CSV file, over a queue batch.
//!
//! A resource that has `fn import(action: ImportAction<Subscriber>) -> ImportAction<Subscriber>`
//! offers an Import button above its list. Its dialog maps the file's columns to the import's, and the
//! panel keeps the rows on its files disk, or the import's [`file_disk`](ImportAction::file_disk), and
//! dispatches a batch: a job for each
//! [`chunk_size`](ImportAction::chunk_size) rows, then a callback that notifies the user who asked
//! for the import with how many rows it wrote, and links them to a CSV file of the rows that failed.
//!
//! Each row is written through the resource's form, as the create and edit pages write it: the form's
//! typed rules validate it, the policy's `create` or `update` authorizes it, the query scope bounds
//! the records it may update, and the hooks and write events run. A row that fails any of them lands
//! in the failures' file with its reason, and the other rows are written. Each job checks the panel's
//! access rule again before it writes, and a file of more than [`max_rows`](ImportAction::max_rows)
//! rows is refused before any is written.
//!
//! `#[halogen::resource]` generates the batch's job and callback for each resource in the host crate,
//! as it does a queued export's (see [`QueuedExport`](crate::export::QueuedExport)).

mod column;
pub(crate) mod csv;

use std::borrow::Cow;
use std::marker::PhantomData;

use laravel::auth::Authenticatable;
use laravel::storage::Disk;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use column::Column;
pub use column::ImportColumn;

use crate::export::{self, file_path, owner, work_directory};
use crate::form::{Form, FormValue, disk};
use crate::http::PanelUser;
use crate::resource::ResourceAbility;
use crate::schema::{self, Status};
use crate::{ModelColumn, Notification, NotificationAction, Panel, Resource};

/// The most rows a file may hold, unless [`ImportAction::max_rows`] sets another.
pub const MAX_ROWS: u64 = 10_000;

/// How many rows each job of an import writes, unless [`ImportAction::chunk_size`] sets another.
pub const CHUNK_SIZE: u64 = 100;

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
pub struct ImportAction<M> {
    importer: Importer,
    model: PhantomData<fn() -> M>,
}

/// An import without its model's type, which the panel's import request and jobs run.
#[derive(Debug, Clone)]
pub struct Importer {
    columns: Vec<Column>,
    max_rows: u64,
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
    pub fn check(&self, form: &Form<M>) -> Result<(), String> {
        let importer = &self.importer;
        if importer.columns.is_empty() {
            return Err("the import has no columns: add them with `columns`".into());
        }
        let names = importer.columns.iter().map(|column| column.name);
        for name in names.chain(importer.fills.keys().map(String::as_str)) {
            if !form
                .fields()
                .any(|field| field.name() == name && !field.is_extra_input())
            {
                return Err(format!(
                    "the import writes `{name}` through the form, which has no field for it: add one"
                ));
            }
        }
        for (index, column) in importer.columns.iter().enumerate() {
            if importer.columns[..index].iter().any(|other| other.name == column.name) {
                return Err(format!("the import has two `{}` columns", column.name));
            }
        }
        if importer.is_update_only && importer.resolve.is_none() {
            return Err("the import only updates records, which it finds by `resolve_record`: add it".into());
        }
        if let Some(resolve) = importer.resolve
            && importer.column(resolve).is_none()
        {
            return Err(format!(
                "the import resolves records by `{resolve}`, which it doesn't import: add an `ImportColumn` for it"
            ));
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
                    label: column.label.clone().unwrap_or_else(|| {
                        form.fields()
                            .find(|field| field.name() == column.name)
                            .map(|field| field.label())
                            .unwrap_or_else(|| column.name.into())
                    }),
                    is_mapping_required: column.is_mapping_required,
                })
                .collect(),
            max_rows: self.importer.max_rows,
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

    /// The disk that [`ImportAction::file_disk`] named, if any.
    pub fn file_disk(&self) -> Option<&str> {
        self.file_disk.as_deref()
    }

    fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|column| column.name == name)
    }

    /// Which of `headers`, the file's first row, each column reads, by the column's name: the one
    /// that `mapping` names, or for a column that it leaves out, the header that is the column's name
    /// or label, ignoring case. A `null` in `mapping` leaves the column out. Fails with the message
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
                header.eq_ignore_ascii_case(column.name)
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
                None if column.is_mapping_required => missing.push(column.name),
                None => {}
            }
        }
        if missing.is_empty() { Ok(mapped) } else { Err(missing) }
    }
}

/// An import on its way through a queue batch, which its jobs and its callback carry:
/// `#[halogen::resource]` dispatches it through [`Resource::queue_import`].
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
}

/// A row that the import didn't write, and why.
#[derive(Debug, Serialize, Deserialize)]
struct Failure {
    row: Vec<String>,
    error: String,
}

impl QueuedImport {
    /// Keeps `rows`, the file's rows after its header, for the jobs of `user`'s import into the
    /// resource `resource`, on the import's file disk, or else on `files_disk`, the panel's.
    pub(crate) async fn store<U: Authenticatable>(
        resource: &str,
        user: &U,
        importer: &Importer,
        files_disk: Option<&str>,
        headers: Vec<String>,
        mapping: Vec<(String, usize)>,
        rows: Vec<Vec<String>>,
    ) -> laravel::Result<Self> {
        let import = Self {
            id: laravel::str::ulid().to_string(),
            resource: resource.to_owned(),
            owner: owner(user),
            headers,
            mapping,
            rows: rows.len() as u64,
            chunk_size: importer.chunk_size,
            disk: importer.file_disk().or(files_disk).map(str::to_owned),
        };
        let disk = import.disk()?;
        let size = usize::try_from(import.chunk_size).unwrap_or(usize::MAX);
        for (chunk, rows) in (0..).zip(rows.chunks(size)) {
            disk.put(&import.input_path(chunk), serde_json::to_vec(rows)?).await?;
        }
        Ok(import)
    }

    /// How many jobs write the rows.
    pub fn chunks(&self) -> u64 {
        self.rows.div_ceil(self.chunk_size)
    }

    /// The name of the batch, `halogen.import.{resource}`, which `halogen::testing` asserts on.
    pub fn batch_name(&self) -> String {
        format!("halogen.import.{}", self.resource)
    }

    /// Writes the rows of the job `chunk` as `user`, once the panel's access rule and the policy's
    /// import ability let them in, and keeps those that fail for the callback.
    pub async fn run_chunk<U: PanelUser>(&self, user: &U, chunk: u64) -> laravel::Result<()> {
        let panel = laravel::resolve::<Panel<U>>().await?;
        panel.access.check(user).await?.authorize()?;
        let resource = &**panel.find(&self.resource)?;
        let importer = resource.importer().ok_or_else(|| laravel::abort(404))?;
        if !resource.can(user, ResourceAbility::Import).await? {
            return Err(laravel::abort(403));
        }
        let related = panel.related_resources(resource);
        let disk = self.disk()?;
        let rows: Vec<Vec<String>> = disk.json(&self.input_path(chunk)).await?;
        let mut failures = Vec::new();
        for row in rows {
            let row = Row {
                headers: &self.headers,
                mapping: &self.mapping,
                cells: &row,
            };
            let written = write_row(&panel, resource, importer, &related, user, &row).await;
            if let Err(error) = written {
                failures.push(Failure {
                    error: reason(&panel, &error),
                    row: row.cells.to_vec(),
                });
            }
        }
        disk.put(&self.failures_path(chunk), serde_json::to_vec(&failures)?)
            .await
    }

    /// Writes the file of the rows that failed, deletes the jobs' rows, and returns the notification
    /// that tells the user who asked for the import how it went.
    pub async fn finish<U: PanelUser>(&self) -> laravel::Result<Notification> {
        let panel = laravel::resolve::<Panel<U>>().await?;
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
            disk.put(&self.failures_file(), self.failures_csv(&panel, failures))
                .await?;
            body = format!("{body} {}", panel.trans_choice("imports.completed.failed", failed));
            let url = panel.url(&format!("/{}/imports/{}/failures", self.resource, self.id));
            notification = notification.status(Status::Warning).actions([NotificationAction::new(
                panel.trans("imports.completed.download_failures", &[]),
            )
            .url(url)
            .open_url_in_new_tab()
            .mark_as_read()]);
        } else {
            notification = notification.status(Status::Success);
        }
        disk.delete_directory(&self.work_directory()).await?;
        Ok(notification.body(body))
    }

    /// Deletes the jobs' rows, and returns the notification that tells the user who asked for the
    /// import that it stopped. The rows written before it stopped stay written.
    pub async fn fail<U: PanelUser>(&self) -> laravel::Result<Notification> {
        let panel = laravel::resolve::<Panel<U>>().await?;
        self.disk()?.delete_directory(&self.work_directory()).await?;
        Ok(Notification::new(panel.trans("imports.failed.title", &[]))
            .body(panel.trans("imports.failed.body", &[]))
            .status(Status::Danger))
    }

    /// The CSV file of the failed rows: the file's columns, then why each failed, every cell kept
    /// from running as a formula.
    fn failures_csv<U: PanelUser>(&self, panel: &Panel<U>, failures: Vec<Failure>) -> String {
        let error = panel.trans("imports.failures.error", &[]);
        let header = self.headers.iter().map(String::as_str).chain([error.as_str()]);
        let mut file = format!(
            "{}{}",
            export::csv::BOM,
            export::csv::line(header.map(|cell| (cell.into(), true)))
        );
        for failure in &failures {
            let mut cells: Vec<Cow<'_, str>> = failure.row.iter().map(|cell| cell.as_str().into()).collect();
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
        work_directory(&self.owner, &self.resource, &self.id)
    }

    fn failures_file(&self) -> String {
        file_path(&self.owner, &self.resource, &failures_name(&self.id))
    }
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
/// records of the related resource.
pub(crate) async fn write_row<U: PanelUser>(
    panel: &Panel<U>,
    resource: &dyn Resource<U>,
    importer: &Importer,
    related: &[(&str, &dyn Resource<U>)],
    user: &U,
    row: &Row<'_>,
) -> laravel::Result<()> {
    let mut input = Map::new();
    for (name, index) in row.mapping {
        let column = importer
            .column(name)
            .ok_or_else(|| laravel::Error::msg(format!("the import has no `{name}` column")))?;
        let cell = row.cells.get(*index).map_or("", String::as_str);
        let mut value = column.value(cell);
        if let Some(title) = column.related
            && !value.is_null()
        {
            let (_, resource) = related
                .iter()
                .find(|(key, _)| *key == column.name)
                .ok_or_else(|| laravel::Error::msg(format!("the panel has no resource for `{name}`")))?;
            value = resource.find_key(user, title, value).await?.ok_or_else(|| {
                let header = row.headers.get(*index).map_or(column.name, String::as_str);
                InvalidInput::new().with(
                    column.name,
                    panel.trans("imports.row.no_match", &[("column", &header), ("value", &cell.trim())]),
                )
            })?;
        }
        input.insert(name.clone(), value);
    }
    if importer.is_update_only {
        let resolve = importer.resolve.unwrap_or_default();
        let value = input.get(resolve).cloned().unwrap_or(Value::Null);
        if value.is_null() || resource.find_key(user, resolve, value).await?.is_none() {
            return Err(laravel::abort(404));
        }
    }
    resource
        .import_row(user, input, related, panel.database_transactions)
        .await
}

/// The name of the file of the failed rows of the import `id`.
pub(crate) fn failures_name(id: &str) -> String {
    format!("{id}-failures.csv")
}

/// Why a row wasn't written, as the failures' file says it: the messages of the fields that failed
/// validation, a client error's message, or for a server error, which may hold what the user mustn't
/// see, that the row failed.
pub(crate) fn reason<U: PanelUser>(panel: &Panel<U>, error: &laravel::Error) -> String {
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
        assert!(action().check(&form).unwrap_err().contains("`views`"));
        let both = Form::<Post>::new().components((TextInput::new(Post::TITLE), TextInput::new(Post::VIEWS)));
        assert_eq!(action().check(&both), Ok(()));
        assert!(
            action()
                .resolve_record(Post::PUBLISHED)
                .check(&both)
                .unwrap_err()
                .contains("`published`")
        );
        assert!(ImportAction::<Post>::new().check(&both).is_err());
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
