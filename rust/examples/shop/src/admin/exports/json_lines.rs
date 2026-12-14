//#region resources/exports/4
use halogen::export::{ExportFormat, ExportedColumn};
use halogen::i18n::Label;
use laravel::storage::Bytes;
use laravel::stream::{BoxStream, TryStreamExt};
use serde_json::{Map, Value};

/// One JSON object a line, which the warehouse's stock system reads.
pub struct JsonLines;

impl ExportFormat for JsonLines {
    fn id(&self) -> &'static str {
        "json-lines"
    }

    fn label(&self) -> Option<Label> {
        Some("JSON Lines".into())
    }

    fn extension(&self) -> &'static str {
        "jsonl"
    }

    fn content_type(&self) -> &'static str {
        "application/jsonl"
    }

    fn write(
        &self,
        columns: Vec<ExportedColumn>,
        rows: BoxStream<'static, laravel::Result<Vec<Value>>>,
    ) -> BoxStream<'static, laravel::Result<Bytes>> {
        let names: Vec<String> = columns
            .iter()
            .map(|column| column.name().to_owned())
            .collect();
        Box::pin(rows.map_ok(move |cells| {
            let line: Map<String, Value> = names.iter().cloned().zip(cells).collect();
            Bytes::from(format!("{}\n", Value::Object(line)))
        }))
    }
}
//#endregion resources/exports/4
