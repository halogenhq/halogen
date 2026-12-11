use std::marker::PhantomData;

use laravel::stream::TryStreamExt;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::TestPanel;
use super::panel::TableOf;
use crate::export::{ExportFormat, ExportRequest};
use crate::http::PanelUser;
use crate::import::{self, Caps, Row, csv};
use crate::resource::{ResourceAbility, TableQuery};
use crate::{ModelColumn, ModelResource, Resource};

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
            model: PhantomData,
        }
    }

    /// Reads `column` from the file's column headed `header`.
    pub fn column<C: ModelColumn<M>>(mut self, column: C, header: &str) -> Self {
        self.headers.push((column.name(), header.to_owned()));
        self
    }

    pub(super) fn into_pairs(self) -> impl Iterator<Item = (&'static str, String)> {
        self.headers.into_iter()
    }
}

impl<M> Default for ImportMapping<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// What the user picks in an export's dialog: the columns of the file, by name, its kind, and the
/// selected records, by key, which [`TestPanel::export_with`] and [`TestPanel::export_rows_with`]
/// send. Each that it leaves out keeps the dialog's default.
#[derive(Debug, Clone, Default)]
pub struct ExportChoice {
    columns: Option<Vec<String>>,
    format: Option<ExportFormat>,
    keys: Option<Vec<String>>,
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

    /// Picks the kind of file.
    pub fn format(mut self, format: ExportFormat) -> Self {
        self.format = Some(format);
        self
    }

    /// Exports the records whose route keys are `keys` alone, as the bulk export of a selection does.
    pub fn keys<K: ToString>(mut self, keys: impl IntoIterator<Item = K>) -> Self {
        self.keys = Some(keys.into_iter().map(|key| key.to_string()).collect());
        self
    }

    /// The fields of the export's request body.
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
        body
    }
}

/// What the import did with a row that [`TestPanel::import_row`] wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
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
            panel.access.check(user).await?.authorize()?;
            let resource = &**panel.find(R::default().identity().slug())?;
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
            let mapping: Map<String, Value> = mapping
                .into_pairs()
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
                        .map_or(name, |column| &column.label);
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
    /// offer.
    pub async fn export_rows_with<R>(&self, user: &U, choice: ExportChoice) -> laravel::Result<Vec<Vec<String>>>
    where
        R: Resource<U> + ModelResource<User = U> + Default,
        T: TableOf<R::Model>,
    {
        self.scope(async move || {
            let panel = crate::panel::current::<U>().await?;
            panel.access.check(user).await?.authorize()?;
            let resource = panel.find(R::default().identity().slug())?;
            if !resource.authorization().can(user, ResourceAbility::Export).await? {
                return Err(laravel::abort(403));
            }
            let query_string = self.query_string();
            let request = ExportRequest {
                query: TableQuery::parse(query_string).with_defaults(&resource.schema().declared().table, query_string),
                columns: choice.columns,
                format: Some(ExportFormat::Csv),
                keys: choice.keys,
                ..ExportRequest::default()
            };
            let export = resource
                .exports()
                .ok_or_else(|| laravel::abort(404))?
                .export(user, request)
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            let text: Vec<String> = export.into_body().try_collect().await?;
            csv::read(text.concat().as_bytes(), 0, Caps::NONE).map_err(|_| laravel::Error::msg("the export isn't CSV"))
        })
        .await
    }
}
