use std::marker::PhantomData;
use std::sync::{Arc, Mutex, PoisonError};

use laravel::storage::Bytes;
use laravel::stream::{BoxStream, TryStreamExt, try_stream};
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::TestPanel;
use super::panel::TableOf;
use crate::action::Input;
use crate::dialog_options::choose;
use crate::export::{Csv, ExportFormat, ExportRequest, ExportedColumn};
use crate::form::translatable::asked_locale;
use crate::i18n::Label;
use crate::import::{self, Caps, Row, csv};
use crate::resource::{ResourceAbility, TableQuery};
use crate::{ModelColumn, ModelResource, PanelUser, Resource};

/// Which header of an import's file each of the import's columns reads, as the import dialog maps
/// them, typed by the model's columns:
///
/// ```ignore
/// ImportMapping::<Post>::new().column(Post::title, "Headline").column(Post::excerpt, "Teaser")
/// ```
///
/// A column that it doesn't map reads the header that is its name or label, ignoring case.
pub struct ImportMapping<M> {
    headers: Vec<(&'static str, String)>,
    options: Option<Map<String, Value>>,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for ImportMapping<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ImportMapping").finish_non_exhaustive()
    }
}

impl<M> ImportMapping<M> {
    /// Maps no column: each reads the header that is its name or label.
    pub fn new() -> Self {
        Self {
            headers: Vec::new(),
            options: None,
            model: PhantomData,
        }
    }

    /// Reads `column` from the file's column headed `header`.
    pub fn column<C: ModelColumn<M>>(mut self, column: C, header: &str) -> Self {
        self.headers.push((column.name(), header.to_owned()));
        self
    }

    /// Chooses the options that the dialog asks for (see
    /// [`ImportAction::options`](crate::import::ImportAction::options)), as
    /// `SignUpOptions { confirm: true }`.
    pub fn options<I: Input>(mut self, options: I) -> Self {
        self.options = Some(values(options));
        self
    }

    // The fields of the request's form beside the file.
    pub(super) fn into_form(self) -> Vec<(String, String)> {
        let options = self
            .options
            .map(|options| ("options".to_owned(), Value::Object(options).to_string()));
        let headers = self.headers.into_iter();
        headers
            .map(|(column, header)| (format!("mapping[{column}]"), header))
            .chain(options)
            .collect()
    }
}

fn values<I: Input>(options: I) -> Map<String, Value> {
    match serde_json::to_value(options) {
        Ok(Value::Object(values)) => values,
        _ => Map::new(),
    }
}

impl<M> Default for ImportMapping<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// An export format for a test of a panel whose export offers a host's or a plugin's
/// [`ExportFormat`]: its file is a JSON line for each row, of the cells by column name, sent as it is
/// written under `application/octet-stream`, and it records the columns and the rows of each file
/// that it wrote. A clone shares what it records, so a test keeps one:
///
/// ```ignore
/// let format = FakeExportFormat::new("json-lines", "jsonl");
/// // The resource's `fn export` offers `action.formats((Csv, format.clone()))`.
/// app.halogen()
///     .export_with::<SubscriberResource>(ExportChoice::new().format(format.clone()))
///     .acting_as(&admin)
///     .follow_redirects()
///     .await
///     .assert_ok();
/// format.assert_wrote(&["email", "name"], 3);
/// ```
pub struct FakeExportFormat {
    id: &'static str,
    extension: &'static str,
    files: Arc<Mutex<Vec<WrittenFile>>>,
}

#[derive(Debug, Clone)]
struct WrittenFile {
    columns: Vec<String>,
    rows: usize,
}

impl Clone for FakeExportFormat {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            extension: self.extension,
            files: Arc::clone(&self.files),
        }
    }
}

impl std::fmt::Debug for FakeExportFormat {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FakeExportFormat")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl FakeExportFormat {
    /// A format whose ID is `id`, which the dialog names by it, and whose files end in `extension`.
    pub fn new(id: &'static str, extension: &'static str) -> Self {
        Self {
            id,
            extension,
            files: Arc::default(),
        }
    }

    /// Asserts that the format wrote a file of the columns named `columns`, in their order, and of
    /// `rows` rows.
    ///
    /// # Panics
    ///
    /// When it wrote no such file.
    #[track_caller]
    pub fn assert_wrote(&self, columns: &[&str], rows: usize) {
        let files = self.files.lock().unwrap_or_else(PoisonError::into_inner).clone();
        assert!(
            files.iter().any(|file| file.columns == columns && file.rows == rows),
            "the export format `{}` wrote no file of {rows} rows of the columns {columns:?}, but wrote {files:?}",
            self.id,
        );
    }

    /// Asserts that the format wrote no file.
    ///
    /// # Panics
    ///
    /// When it wrote one.
    #[track_caller]
    pub fn assert_nothing_written(&self) {
        let files = self.files.lock().unwrap_or_else(PoisonError::into_inner).clone();
        assert!(files.is_empty(), "the export format `{}` wrote {files:?}", self.id);
    }
}

impl ExportFormat for FakeExportFormat {
    fn id(&self) -> &'static str {
        self.id
    }

    fn label(&self) -> Option<Label> {
        Some(self.id.into())
    }

    fn extension(&self) -> &'static str {
        self.extension
    }

    fn content_type(&self) -> &'static str {
        "application/octet-stream"
    }

    fn write(
        &self,
        columns: Vec<ExportedColumn>,
        mut rows: BoxStream<'static, laravel::Result<Vec<Value>>>,
    ) -> BoxStream<'static, laravel::Result<Bytes>> {
        let files = Arc::clone(&self.files);
        let names: Vec<String> = columns.iter().map(|column| column.name().to_owned()).collect();
        Box::pin(try_stream! {
            // A queued export prepares a body that it never reads, which writes no file.
            let index = {
                let mut files = files.lock().unwrap_or_else(PoisonError::into_inner);
                files.push(WrittenFile {
                    columns: names.clone(),
                    rows: 0,
                });
                files.len() - 1
            };
            while let Some(cells) = rows.try_next().await? {
                let line: Map<String, Value> = names.iter().cloned().zip(cells).collect();
                files.lock().unwrap_or_else(PoisonError::into_inner)[index].rows += 1;
                yield Bytes::from(format!("{}\n", Value::Object(line)));
            }
        })
    }
}

/// What the user picks in an export's dialog: the columns of the file, by name, its kind, its options,
/// and the selected records, by key, which [`TestPanel::export_with`] and [`TestPanel::export_rows_with`]
/// send. Each that it leaves out keeps the dialog's default.
#[derive(Debug, Clone, Default)]
pub struct ExportChoice {
    columns: Option<Vec<String>>,
    format: Option<String>,
    keys: Option<Vec<String>>,
    options: Option<Map<String, Value>>,
}

impl ExportChoice {
    /// The dialog as it opens.
    pub fn new() -> Self {
        Self::default()
    }

    /// Checks the columns named `names` alone, as a column's name, `title`, or a relation column's,
    /// `tags__name` or `comments_count`.
    pub fn columns<'n>(mut self, names: impl IntoIterator<Item = &'n str>) -> Self {
        self.columns = Some(names.into_iter().map(str::to_owned).collect());
        self
    }

    /// Picks the kind of file, as `Xlsx` or a plugin's format.
    pub fn format(mut self, format: impl ExportFormat) -> Self {
        self.format = Some(format.id().to_owned());
        self
    }

    /// Exports the records whose route keys are `keys` alone, as the bulk export of a selection does.
    pub fn keys<K: ToString>(mut self, keys: impl IntoIterator<Item = K>) -> Self {
        self.keys = Some(keys.into_iter().map(|key| key.to_string()).collect());
        self
    }

    /// Chooses the options that the dialog asks for (see
    /// [`ExportAction::options`](crate::export::ExportAction::options)), as
    /// `ReportOptions { masked: true }`.
    pub fn options<I: Input>(mut self, options: I) -> Self {
        self.options = Some(values(options));
        self
    }

    pub(super) fn into_body(self) -> Map<String, Value> {
        let mut body = Map::new();
        if let Some(columns) = self.columns {
            body.insert("columns".into(), columns.into());
        }
        if let Some(format) = self.format {
            body.insert("format".into(), serde_json::to_value(format).unwrap_or_default());
        }
        if let Some(keys) = self.keys {
            body.insert("keys".into(), keys.into());
        }
        if let Some(options) = self.options {
            body.insert("options".into(), options.into());
        }
        body
    }
}

/// What the import did with a row that [`TestPanel::import_row`] wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImportOutcome {
    /// The row created a record, or updated the one that it resolves to.
    Imported,
    /// The row wasn't written, for the reason that the file of failed rows gives: the messages of
    /// its fields' validation, or a client error's message, such as a policy's denial.
    Failed(String),
}

impl<U: PanelUser, T> TestPanel<'_, U, T> {
    /// Writes one row of an import into `R`'s records as `user`, as a job of the import's queue batch
    /// writes it, without a file, a queue or a notification, in the panel and under the
    /// [`tenant`](Self::tenant) that the requests go to: `cells` are the file's headers with the
    /// row's cells, and `mapping` the headers that the import's columns read.
    ///
    /// ```ignore
    /// let outcome = app
    ///     .halogen()
    ///     .import_row::<SubscriberResource>(&moderator, [("Email", "not an address")], ImportMapping::new())
    ///     .await?;
    /// assert_eq!(outcome, ImportOutcome::Failed("The email field must be a valid email address.".into()));
    /// ```
    ///
    /// # Errors
    ///
    /// As the import's request fails: a `404` when `R` has no import, a `403` when `user` may not
    /// import its records or use the panel, and a validation error when the row lacks a column that the
    /// import requires. A server error of the write fails too, rather than becoming the failed row's
    /// reason, so that the test shows its cause.
    pub async fn import_row<'c, R>(
        &self,
        user: &U,
        cells: impl IntoIterator<Item = (&'c str, &'c str)>,
        mapping: ImportMapping<R::Model>,
    ) -> laravel::Result<ImportOutcome>
    where
        R: Resource<U> + ModelResource<User = U> + Default,
    {
        self.scope(async move || {
            let panel = crate::panel::current::<U>().await?;
            panel.access.rule.check(user).await?.authorize()?;
            let resource = &*panel.resource_at(user, &self.slug::<R>()).await?;
            let importer = resource
                .imports()
                .and_then(|imports| imports.importer())
                .ok_or_else(|| laravel::abort(404))?;
            if !resource.authorization().can(user, ResourceAbility::Import).await? {
                return Err(laravel::abort(403));
            }
            let (headers, cells): (Vec<String>, Vec<String>) = cells
                .into_iter()
                .map(|(header, cell)| (header.to_owned(), cell.to_owned()))
                .unzip();
            let options = choose(importer.options_form(), user, mapping.options).await?;
            let options = importer.decode_options(&options)?;
            let mapping: Map<String, Value> = mapping
                .headers
                .into_iter()
                .map(|(column, header)| (column.to_owned(), Value::String(header)))
                .collect();
            let schema = resource.schema().declared().table.importer.unwrap_or_default();
            let mapping = importer.map(&headers, &mapping, &schema).map_err(|missing| {
                let mut errors = InvalidInput::new();
                for name in missing {
                    let label = schema
                        .columns
                        .iter()
                        .find(|column| column.name == name)
                        .map_or(name.as_str(), |column| column.label.as_str());
                    errors.add(
                        format!("mapping.{name}"),
                        panel.trans("imports.mapping.required", &[("column", &label)]),
                    );
                }
                laravel::Error::from(errors)
            })?;
            let related = panel.related_resources(resource);
            let row = Row {
                headers: &headers,
                mapping: &mapping,
                cells: &cells,
                options: options.as_ref(),
            };
            match import::write_row(&panel, resource, importer, &related, user, &row, None).await {
                Ok(()) => Ok(ImportOutcome::Imported),
                Err(error) if error.status().is_server_error() && error.downcast_ref::<InvalidInput>().is_none() => {
                    Err(error)
                }
                Err(error) => Ok(ImportOutcome::Failed(import::reason(&panel, &error))),
            }
        })
        .await
    }

    /// The rows of `R`'s CSV export as `user`, as its download streams them, in the panel and under the
    /// [`tenant`](Self::tenant) that the requests go to, of the records that the panel's
    /// [`search`](Self::search), [`sort`](Self::sort) and [`filter`](Self::filter)s select,
    /// with the table's defaults, up to the export's row cap. The header row comes first, and each
    /// row is a list of its cells, as a spreadsheet reads them, so that a cell kept from running as a
    /// formula starts with its `'`.
    ///
    /// ```ignore
    /// let rows = app.halogen().filter(Post::published, true).export_rows::<PostResource>(&editor).await?;
    /// assert_eq!(rows[0][0], "Title");
    /// ```
    ///
    /// # Errors
    ///
    /// As the export's request fails: a `404` when `R` has no export, and a `403` when `user` may not
    /// export its records or use the panel.
    pub async fn export_rows<R>(&self, user: &U) -> laravel::Result<Vec<Vec<String>>>
    where
        R: Resource<U> + ModelResource<User = U> + Default,
        T: TableOf<R::Model>,
    {
        self.export_rows_with::<R>(user, ExportChoice::new()).await
    }

    /// The rows of `R`'s CSV export as [`export_rows`](Self::export_rows) reads them, with the
    /// columns and the selected records that `choice` picks in the export's dialog.
    ///
    /// ```ignore
    /// let choice = ExportChoice::new().columns(["email"]).keys([ann.id]);
    /// let rows = app.halogen().export_rows_with::<SubscriberResource>(&admin, choice).await?;
    /// ```
    ///
    /// # Errors
    ///
    /// As [`export_rows`](Self::export_rows), and a `422` for a column that the export doesn't
    /// offer or an option that isn't valid.
    pub async fn export_rows_with<R>(&self, user: &U, choice: ExportChoice) -> laravel::Result<Vec<Vec<String>>>
    where
        R: Resource<U> + ModelResource<User = U> + Default,
        T: TableOf<R::Model>,
    {
        self.scope(async move || {
            let panel = crate::panel::current::<U>().await?;
            panel.access.rule.check(user).await?.authorize()?;
            let resource = panel.list_at(user, &self.list_path::<R>()).await?;
            if !resource.authorization().can(user, ResourceAbility::Export).await? {
                return Err(laravel::abort(403));
            }
            let exports = resource.exports().ok_or_else(|| laravel::abort(404))?;
            let query_string = self.query_string();
            let request = ExportRequest {
                query: TableQuery {
                    locale: asked_locale(query_string),
                    ..TableQuery::parse(query_string).apply_defaults(&resource.schema().declared().table, query_string)
                },
                columns: choice.columns,
                format: Some(Csv.id().to_owned()),
                keys: choice.keys,
                options: choose(exports.options_form(), user, choice.options).await?,
                ..ExportRequest::default()
            };
            let export = exports
                .export(user, request)
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            let chunks: Vec<Bytes> = export.into_body().try_collect().await?;
            csv::read(&chunks.concat(), 0, Caps::NONE).map_err(|_| laravel::Error::msg("the export isn't CSV"))
        })
        .await
    }
}
