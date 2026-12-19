use std::sync::Arc;
use std::time::{Duration, Instant};

use laravel::http::Download;
use laravel::storage::Bytes;
use laravel::stream::{BoxStream, TryStreamExt, try_stream};
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::column::Column;
use super::{ExportAction, ExportFormat, ExportedColumn, QueuedExport, Sheet};
use crate::dialog_options::OptionsForm;
use crate::i18n;
use crate::model_column::RelationKey;
use crate::relation_manager::Managed;
use crate::resource::engine::records::Records;
use crate::resource::engine::viewer::Viewer;
use crate::resource::{ErasedRecord, TableQuery};
use crate::schema;
use crate::table::TableSpec;

/// What the user asks of an export, as the export's dialog sends it to `POST {resource}/exports`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportRequest {
    /// The list's search, filters, tab and sort, which select the records and their order.
    pub query: TableQuery,
    /// The names of the columns to write, in any order: the file keeps the sheet's. None writes those
    /// that the dialog starts with checked.
    pub columns: Option<Vec<String>>,
    /// The ID of the kind of file, or none for the first that the action offers.
    pub format: Option<String>,
    /// The route keys of the records selected in the table, which [`ExportBulkAction`](super::ExportBulkAction) exports among
    /// those that the query selects: at most the table's `max_selectable_records`. None exports every
    /// record that the query selects.
    pub keys: Option<Vec<String>>,
    /// The route keys of the records that a selection of every matching record leaves out, which
    /// the export leaves out too when `keys` is none.
    #[serde(default)]
    pub except: Vec<String>,
    /// The valid values of the fields that [`ExportAction::options`] asks for.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub options: Map<String, Value>,
}

/// What an [`ExportAction`] declares, which the resource reads.
pub struct ExportSpec {
    pub(super) columns: Vec<Column>,
    pub(super) relation_keys: Vec<RelationKey>,
    pub(super) max_rows: u64,
    pub(super) timeout: Duration,
    pub(super) is_queued: bool,
    pub(super) formats: Vec<Arc<dyn ExportFormat>>,
    pub(super) file_disk: Option<String>,
    pub(super) is_selected: bool,
    pub(super) options: Option<OptionsForm>,
}

impl<M> From<ExportAction<M>> for ExportSpec {
    /// # Panics
    ///
    /// When a column reads other options than the action collects.
    #[track_caller]
    fn from(action: ExportAction<M>) -> Self {
        let ExportAction { spec, .. } = action;
        for column in &spec.columns {
            if let Some(problem) = column.options_problem(spec.options.as_ref()) {
                panic!("the export column `{}` {problem}", column.name);
            }
        }
        spec
    }
}

impl std::fmt::Debug for ExportSpec {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ExportSpec")
            .field("max_rows", &self.max_rows)
            .field("is_queued", &self.is_queued)
            .field("file_disk", &self.file_disk)
            .field("is_selected", &self.is_selected)
            .finish_non_exhaustive()
    }
}

impl ExportSpec {
    /// The disk of the queued exports' files, if the action names one.
    pub fn file_disk_name(&self) -> Option<&str> {
        self.file_disk.as_deref()
    }

    /// The media type of the files that end in `extension`, of the first format that the export
    /// offers with that extension, which a queued export's download sends.
    pub fn file_content_type(&self, extension: &str) -> Option<&'static str> {
        self.formats
            .iter()
            .find(|format| format.extension() == extension)
            .map(|format| format.content_type())
    }

    /// The most rows the export streams.
    pub(crate) fn row_cap(&self) -> u64 {
        self.max_rows
    }

    /// Whether an export may run over a queue batch whatever the list's size: the action is
    /// [`queued`](ExportAction::queued), or offers a format that can't stream, such as XLSX. The panel needs
    /// database notifications to send the file's link then.
    pub fn can_queue(&self) -> bool {
        self.is_queued || self.formats.iter().any(|format| !format.is_streamed())
    }

    pub(crate) fn options_form(&self) -> Option<&OptionsForm> {
        self.options.as_ref()
    }

    // Every column that the export may write from `table`, the table that the user sees, with the options that they
    // chose, if any.
    pub(crate) fn sheet(&self, table: &TableSpec, options: &Map<String, Value>) -> laravel::Result<Sheet> {
        let options = self.options.as_ref().map(|form| form.decode(options)).transpose()?;
        Ok(Sheet::new(table, &self.columns, self.is_selected, options.as_ref()))
    }

    pub(crate) fn format(&self, id: &str) -> Option<&dyn ExportFormat> {
        self.formats
            .iter()
            .find(|format| format.id() == id)
            .map(|format| &**format)
    }

    /// The export as the dialog of a user who sees `table` offers it.
    pub fn to_schema(&self, table: &TableSpec) -> schema::Exporter {
        schema::Exporter {
            columns: Sheet::new(table, &self.columns, self.is_selected, None).to_schema(),
            formats: self.formats.iter().map(|format| format.id().to_owned()).collect(),
            format_labels: self
                .formats
                .iter()
                .filter_map(|format| Some((format.id().to_owned(), format.label()?.text())))
                .collect(),
            options: self.options_form().map(|options| options.form().to_schema().components),
        }
    }

    // The columns that `request` chooses from `table`, the table that the viewer sees, and the kind of file it asks for.
    // A column that the sheet doesn't have, a choice of none, and a kind of file that the action doesn't offer are a
    // `422`.
    pub(crate) async fn choose(
        &self,
        table: &TableSpec,
        request: &ExportRequest,
        viewer: &dyn Viewer,
    ) -> laravel::Result<(Sheet, Arc<dyn ExportFormat>)> {
        let chosen = match &request.format {
            None => self.formats.first(),
            Some(id) => self.formats.iter().find(|format| format.id() == id),
        };
        let Some(format) = chosen else {
            let message = viewer.trans("exports.format.unknown", &[]).await?;
            return Err(InvalidInput::new().with("format", message).into());
        };
        match self.sheet(table, &request.options)?.select(request.columns.as_deref()) {
            Ok(sheet) => Ok((sheet, Arc::clone(format))),
            Err(refused) => {
                let message = match &refused {
                    Some(column) => viewer.trans("exports.columns.unknown", &[("column", column)]).await?,
                    None => viewer.trans("exports.columns.required", &[]).await?,
                };
                Err(InvalidInput::new().with("columns", message).into())
            }
        }
    }

    // The export of the `rows` records that `request` selects, as a `format` file of the columns of `sheet`, whose
    // `pages` it reads, and of at most `row_cap` of them when it streams. `attributes` gives each record's JSON with the
    // values of the sheet's relation columns.
    pub(crate) fn prepare(
        &self,
        (sheet, format): (Sheet, Arc<dyn ExportFormat>),
        rows: u64,
        request: ExportRequest,
        mut pages: BoxStream<'static, laravel::Result<Records>>,
        attributes: impl Fn(&ErasedRecord<'_>) -> laravel::Result<Value> + Send + 'static,
    ) -> Export {
        let (max_rows, timeout) = (self.max_rows, self.timeout);
        let columns = sheet.exported_columns();
        let deadline = Instant::now() + timeout;
        let remaining = move || match deadline.saturating_duration_since(Instant::now()) {
            Duration::ZERO => Err(laravel::abort_with(
                504,
                format!("the export didn't finish within {timeout:?}"),
            )),
            remaining => Ok(remaining),
        };
        let cells = try_stream! {
            let mut written = 0;
            while written < max_rows {
                let Some(mut page) = laravel::task::timeout(remaining()?, pages.try_next()).await?? else {
                    break;
                };
                page.truncate(usize::try_from(max_rows - written).unwrap_or(usize::MAX));
                written += page.len() as u64;
                for record in page.iter("") {
                    let cells = sheet.cells(&record, &attributes(&record)?);
                    yield cells;
                }
            }
        };
        Export {
            rows,
            max_rows,
            is_queued: self.is_queued || !format.is_streamed(),
            // The server reads the body once the panel's middleware has returned.
            body: format.write(columns.clone(), Box::pin(i18n::carrying_translations_through(cells))),
            format,
            file_disk: self.file_disk.clone(),
            request,
            columns,
        }
    }
}

/// An export ready to stream or to queue, which [`ResourceExports::export`](crate::resource::ResourceExports::export)
/// prepares once the user may export the records.
pub struct Export {
    rows: u64,
    max_rows: u64,
    is_queued: bool,
    format: Arc<dyn ExportFormat>,
    file_disk: Option<String>,
    request: ExportRequest,
    columns: Vec<ExportedColumn>,
    body: BoxStream<'static, laravel::Result<Bytes>>,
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
    pub fn format(&self) -> &dyn ExportFormat {
        &*self.format
    }

    /// Whether the list matches more records than the export streams.
    pub fn is_above_row_cap(&self) -> bool {
        self.rows > self.max_rows
    }

    /// Whether the export runs over a queue batch whatever the list's size: the action is queued, or
    /// its format can't stream, as a workbook can't.
    pub fn is_always_queued(&self) -> bool {
        self.is_queued
    }

    /// Whether the export runs over a queue batch: it always does, or the list is above the row cap.
    pub fn is_queued(&self) -> bool {
        self.is_queued || self.is_above_row_cap()
    }

    /// The download of the file, named `name`, whose rows are read and sent as the browser takes
    /// them, with its format's media type.
    pub fn download(self, name: impl Into<String>) -> Download {
        Download::try_stream(name, self.body).content_type(self.format.content_type())
    }

    pub(crate) fn into_body(self) -> BoxStream<'static, laravel::Result<Bytes>> {
        self.body
    }

    pub(crate) fn into_queued<U: laravel::auth::Authenticatable>(
        self,
        resource: &str,
        user: &U,
        files_disk: Option<&str>,
        manager: Option<Managed>,
    ) -> QueuedExport {
        let disk = self.file_disk.or_else(|| files_disk.map(str::to_owned));
        QueuedExport::new(
            resource,
            user,
            self.request,
            self.columns,
            self.format.id(),
            disk,
            manager,
        )
    }
}

#[cfg(test)]
mod tests {
    use std::task::{Context, Poll, Waker};

    use laravel::stream;
    use serde_json::json;

    use laravel::http::IntoResponse;

    use super::*;
    #[cfg(feature = "xlsx")]
    use crate::export::Xlsx;
    use crate::export::{Csv, MAX_ROWS};
    use crate::model_column::fixtures::Post;
    use crate::table::{Table, TextColumn};
    use crate::testing::FakeExportFormat;

    fn prepare(action: &ExportSpec, table: &TableSpec, rows: u64) -> Export {
        action.prepare(
            (action.sheet(table, &Map::new()).unwrap(), Arc::new(Csv)),
            rows,
            ExportRequest::default(),
            Box::pin(stream::iter([Ok(Records::new(vec![Post]))])),
            |_| Ok(json!({ "title": "Hello" })),
        )
    }

    #[test]
    fn an_export_that_runs_out_of_time_fails_after_its_header() {
        let action = ExportAction::<Post>::new().timeout(Duration::ZERO).into();
        let table: TableSpec = Table::<Post>::new().columns((TextColumn::new(Post::TITLE),)).into();
        let mut body = prepare(&action, &table, 1).body;
        let mut context = Context::from_waker(Waker::noop());
        match body.as_mut().poll_next(&mut context) {
            Poll::Ready(Some(Ok(header))) => assert_eq!(header, "\u{feff}Title\r\n".as_bytes()),
            _ => panic!("the header comes first"),
        }
        match body.as_mut().poll_next(&mut context) {
            Poll::Ready(Some(Err(error))) => assert_eq!(error.status(), 504),
            _ => panic!("the export fails once its time is out"),
        }
    }

    #[test]
    fn an_export_above_its_row_cap_is_queued() {
        let action = ExportAction::<Post>::new().max_rows(2).into();
        let table: TableSpec = Table::<Post>::new().into();
        assert!(!prepare(&action, &table, 2).is_above_row_cap());
        assert!(!prepare(&action, &table, 2).is_queued());
        assert!(prepare(&action, &table, 3).is_above_row_cap());
        assert!(prepare(&action, &table, 3).is_queued());
        assert_eq!(ExportSpec::from(ExportAction::<Post>::new()).row_cap(), MAX_ROWS);
    }

    #[test]
    #[cfg(feature = "xlsx")]
    fn a_queued_export_or_one_that_offers_xlsx_may_queue_whatever_its_size() {
        let table: TableSpec = Table::<Post>::new().into();
        let queued = ExportSpec::from(ExportAction::<Post>::new().queued());
        assert!(queued.can_queue() && prepare(&queued, &table, 1).is_queued());
        let xlsx = ExportSpec::from(ExportAction::<Post>::new().formats((Csv, Xlsx)));
        assert!(xlsx.can_queue());
        let workbook = xlsx.prepare(
            (xlsx.sheet(&table, &Map::new()).unwrap(), Arc::new(Xlsx)),
            0,
            ExportRequest::default(),
            Box::pin(stream::iter([])),
            |_| Ok(Value::Null),
        );
        assert!(workbook.is_always_queued());
        assert!(!prepare(&xlsx, &table, 0).is_queued(), "its CSV file streams");
        assert!(!ExportSpec::from(ExportAction::<Post>::new()).can_queue());
    }

    #[test]
    #[cfg(feature = "xlsx")]
    fn the_dialog_offers_the_formats_in_their_order_once_each() {
        let table: TableSpec = Table::<Post>::new().columns((TextColumn::new(Post::TITLE),)).into();
        let action = ExportSpec::from(
            ExportAction::<Post>::new()
                .formats((Xlsx, Csv, Xlsx))
                .without_default_selection(),
        );
        let schema = serde_json::to_value(action.to_schema(&table)).unwrap();
        assert_eq!(
            schema,
            json!({ "columns": [{ "name": "title", "label": "Title" }], "formats": ["xlsx", "csv"] })
        );
    }

    #[test]
    fn the_dialog_names_a_plugins_format_that_the_renderer_doesnt() {
        let table: TableSpec = Table::<Post>::new().columns((TextColumn::new(Post::TITLE),)).into();
        let formats = (Csv, FakeExportFormat::new("json-lines", "jsonl"));
        let action = ExportSpec::from(ExportAction::<Post>::new().formats(formats));
        let schema = serde_json::to_value(action.to_schema(&table)).unwrap();
        assert_eq!(schema["formats"], json!(["csv", "json-lines"]));
        assert_eq!(schema["formatLabels"], json!({ "json-lines": "json-lines" }));
    }

    #[test]
    #[should_panic(expected = "isn't kebab case")]
    fn a_format_whose_id_isnt_kebab_case_is_refused() {
        let _ = ExportAction::<Post>::new().formats(FakeExportFormat::new("JSON Lines", "jsonl"));
    }

    #[laravel::test]
    async fn an_export_in_a_plugins_format_downloads_its_file() -> laravel::Result<()> {
        let format = FakeExportFormat::new("json-lines", "jsonl");
        let action = ExportSpec::from(ExportAction::<Post>::new().formats((Csv, format.clone())));
        let table: TableSpec = Table::<Post>::new().columns((TextColumn::new(Post::TITLE),)).into();
        let chosen = || {
            (
                action.sheet(&table, &Map::new()).unwrap(),
                Arc::clone(&action.formats[1]),
            )
        };
        let export = |chosen| {
            action.prepare(
                chosen,
                1,
                ExportRequest {
                    format: Some("json-lines".into()),
                    ..ExportRequest::default()
                },
                Box::pin(stream::iter([Ok(Records::new(vec![Post]))])),
                |_| Ok(json!({ "title": "Hello" })),
            )
        };

        let download = export(chosen());
        assert!(
            !download.is_queued(),
            "a format that streams downloads during the request"
        );
        assert_eq!(download.format().extension(), "jsonl");
        let response = download.download("posts.jsonl").into_response();
        assert_eq!(response.headers()["content-type"], "application/octet-stream");
        assert_eq!(
            response.headers()["content-disposition"],
            "attachment; filename=\"posts.jsonl\""
        );

        let chunks: Vec<Bytes> = export(chosen()).into_body().try_collect().await?;
        assert_eq!(chunks.concat(), b"{\"title\":\"Hello\"}\n");
        format.assert_wrote(&["title"], 1);
        Ok(())
    }
}
