use std::marker::PhantomData;

use laravel::stream::TryStreamExt;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::TestPanel;
use super::panel::TableOf;
use crate::http::PanelUser;
use crate::import::{self, Row, csv};
use crate::resource::TableQuery;
use crate::{ModelColumn, ModelResource, Panel, Resource};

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
    /// writes it, without a file, a queue or a notification: `cells` are the file's headers with the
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
    /// list its records or use the panel, and a validation error when the row lacks a column that the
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
        let panel = laravel::resolve::<Panel<U>>().await?;
        panel.access.check(user).await?.authorize()?;
        let resource = &**panel.find(R::default().slug())?;
        let importer = resource.importer().ok_or_else(|| laravel::abort(404))?;
        if !resource.can_view_any(user).await? {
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
        let schema = resource.schema().table.importer.unwrap_or_default();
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
        match import::write_row(&panel, resource, importer, &related, user, &row).await {
            Ok(()) => Ok(ImportOutcome::Imported),
            Err(error) if error.status().is_server_error() && error.downcast_ref::<InvalidInput>().is_none() => {
                Err(error)
            }
            Err(error) => Ok(ImportOutcome::Failed(import::reason(&panel, &error))),
        }
    }

    /// The rows of `R`'s CSV export as `user`, as its download streams them, of the records that the
    /// panel's [`search`](Self::search), [`sort`](Self::sort) and [`filter`](Self::filter)s select,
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
    /// list its records or use the panel.
    pub async fn export_rows<R>(&self, user: &U) -> laravel::Result<Vec<Vec<String>>>
    where
        R: Resource<U> + ModelResource<User = U> + Default,
        T: TableOf<R::Model>,
    {
        let panel = laravel::resolve::<Panel<U>>().await?;
        panel.access.check(user).await?.authorize()?;
        let resource = panel.find(R::default().slug())?;
        let query_string = self.query_string();
        let query = TableQuery::parse(query_string).with_defaults(&resource.schema().table, query_string);
        let export = resource.export(user, query).await?.ok_or_else(|| laravel::abort(404))?;
        let text: Vec<String> = export.into_body().try_collect().await?;
        csv::parse(&text.concat()).ok_or_else(|| laravel::Error::msg("the export isn't CSV"))
    }
}
