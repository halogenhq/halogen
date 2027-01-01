use std::borrow::Cow;
use std::sync::Arc;

use laravel::storage::Bytes;
use laravel::stream::{BoxStream, TryStreamExt, try_stream};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::column::cell_text;
use super::csv;
#[cfg(feature = "xlsx")]
use super::xlsx;
use crate::i18n::Label;

const CSV_CHUNK_BYTES: usize = 64 * 1024;

/// A kind of file that an export writes, as Filament's `ExportFormat` contract: the built-in [`Csv`]
/// and [`Xlsx`], or a host's or a plugin's own, such as JSON Lines, which
/// [`ExportAction::formats`](super::ExportAction::formats) offers.
///
/// ```ignore
/// struct JsonLines;
///
/// impl ExportFormat for JsonLines {
///     fn id(&self) -> &'static str {
///         "json-lines"
///     }
///
///     fn label(&self) -> Option<Label> {
///         Some("JSON Lines".into())
///     }
///
///     fn extension(&self) -> &'static str {
///         "jsonl"
///     }
///
///     fn content_type(&self) -> &'static str {
///         "application/jsonl"
///     }
///
///     fn write(
///         &self,
///         columns: Vec<ExportedColumn>,
///         rows: BoxStream<'static, laravel::Result<Vec<Value>>>,
///     ) -> BoxStream<'static, laravel::Result<Bytes>> {
///         let names: Vec<String> = columns.iter().map(|column| column.name().to_owned()).collect();
///         Box::pin(rows.map_ok(move |cells| {
///             let line: Map<String, Value> = names.iter().cloned().zip(cells).collect();
///             Bytes::from(format!("{}\n", Value::Object(line)))
///         }))
///     }
/// }
/// ```
///
/// [`write`](Self::write) receives the columns that the user chose, in the sheet's order, and the
/// rows as they are read, each a cell for each column: a number that its column writes as it is stays
/// a number, and any other cell is its text, as the table shows it. It returns the file's bytes as it
/// writes them, which a streamed export sends as they come and a queued one writes to the files disk,
/// so that neither holds the file in memory. A format whose file can't be sent as it is written, as a
/// workbook can't, isn't [`is_streamed`](Self::is_streamed), and its export always runs over a queue
/// batch.
pub trait ExportFormat: Send + Sync + 'static {
    /// The format's ID among the action's formats, in kebab case, as `csv` or `json-lines`, which the
    /// dialog's request names.
    fn id(&self) -> &'static str;

    /// What the dialog calls the format. The built-in formats have none, and the renderer names them;
    /// a host's or a plugin's format returns its own.
    fn label(&self) -> Option<Label> {
        None
    }

    /// The file's extension, without its dot, as `csv`.
    fn extension(&self) -> &'static str;

    /// The file's media type, as `text/csv; charset=utf-8`.
    fn content_type(&self) -> &'static str;

    /// Whether the file can be sent as it is written, so that an export within the row cap streams
    /// during the request.
    fn is_streamed(&self) -> bool {
        true
    }

    /// The bytes of the file of `rows`, under `columns`.
    fn write(
        &self,
        columns: Vec<ExportedColumn>,
        rows: BoxStream<'static, laravel::Result<Vec<Value>>>,
    ) -> BoxStream<'static, laravel::Result<Bytes>>;
}

/// A column of an export's file, as [`ExportFormat::write`] receives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportedColumn {
    pub(crate) name: String,
    pub(crate) label: String,
    pub(crate) is_protected: bool,
    // Whether the table shows the column's values as numbers, such as an amount with its decimals.
    pub(crate) is_numeric: bool,
}

impl ExportedColumn {
    /// The column's name, as `title` or `tags__name`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The column's header, in the request's locale.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Whether a cell that a spreadsheet would read as a formula is kept from running as one, unless
    /// the column opted out (D12).
    pub fn is_protected(&self) -> bool {
        self.is_protected
    }
}

/// A CSV file in UTF-8, with a byte order mark for Excel, whose cells are kept from running as
/// formulas, unless their column opted out (D12).
#[derive(Debug, Clone, Copy, Default)]
pub struct Csv;

impl ExportFormat for Csv {
    fn id(&self) -> &'static str {
        "csv"
    }

    fn extension(&self) -> &'static str {
        "csv"
    }

    fn content_type(&self) -> &'static str {
        "text/csv; charset=utf-8"
    }

    fn write(
        &self,
        columns: Vec<ExportedColumn>,
        mut rows: BoxStream<'static, laravel::Result<Vec<Value>>>,
    ) -> BoxStream<'static, laravel::Result<Bytes>> {
        Box::pin(try_stream! {
            let header = columns.iter().map(|column| (Cow::Borrowed(column.label.as_str()), column.is_protected));
            yield Bytes::from(format!("{}{}", csv::BOM, csv::line(header)));
            let mut lines = String::new();
            while let Some(cells) = rows.try_next().await? {
                let cells = cells
                    .iter()
                    .zip(&columns)
                    .map(|(cell, column)| (Cow::Owned(cell_text(cell)), column.is_protected));
                lines.push_str(&csv::line(cells));
                if lines.len() >= CSV_CHUNK_BYTES {
                    yield Bytes::from(std::mem::take(&mut lines));
                }
            }
            if !lines.is_empty() {
                yield Bytes::from(lines);
            }
        })
    }
}

/// An Excel workbook, whose cells hold text and numbers, never formulas, and whose rows go on over
/// more sheets beyond what one holds. A workbook is a zip archive, which can't be sent as it is
/// written, so an XLSX export is always queued. It needs the `xlsx` feature, which is on by default.
#[cfg(feature = "xlsx")]
#[derive(Debug, Clone, Copy, Default)]
pub struct Xlsx;

#[cfg(feature = "xlsx")]
impl ExportFormat for Xlsx {
    fn id(&self) -> &'static str {
        "xlsx"
    }

    fn extension(&self) -> &'static str {
        "xlsx"
    }

    fn content_type(&self) -> &'static str {
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    }

    fn is_streamed(&self) -> bool {
        false
    }

    /// Writes the workbook through a temporary file, a row at a time in `rust_xlsxwriter`'s constant
    /// memory mode, then reads the file back 64 KiB at a time.
    fn write(
        &self,
        columns: Vec<ExportedColumn>,
        mut rows: BoxStream<'static, laravel::Result<Vec<Value>>>,
    ) -> BoxStream<'static, laravel::Result<Bytes>> {
        Box::pin(try_stream! {
            let mut writer = xlsx::Writer::new(columns)?;
            while let Some(cells) = rows.try_next().await? {
                writer.push(cells)?;
            }
            let file = tempfile::NamedTempFile::new()?.into_temp_path();
            let saved = file.to_path_buf();
            laravel::task::spawn_blocking(move || writer.save(&saved))
                .await
                .map_err(|error| laravel::Error::msg(error.to_string()))??;
            let mut bytes = xlsx::read_file(std::fs::File::open(&file)?);
            while let Some(chunk) = bytes.try_next().await? {
                yield chunk;
            }
        })
    }
}

/// The formats that [`ExportAction::formats`](super::ExportAction::formats) offers: one format, an
/// array of one kind, or a tuple of different kinds, as `(Xlsx, Csv, JsonLines)`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of an export's formats",
    label = "expected a format, an array or a tuple of formats",
    note = "pass `Csv`, `Xlsx` or a type that implements `halogen::export::ExportFormat`, or several, as `(Xlsx, Csv)`"
)]
pub trait IntoExportFormats {
    /// The formats, in their order.
    fn into_export_formats(self) -> Vec<Arc<dyn ExportFormat>>;
}

impl<F: ExportFormat> IntoExportFormats for F {
    fn into_export_formats(self) -> Vec<Arc<dyn ExportFormat>> {
        vec![Arc::new(self)]
    }
}

impl<F: ExportFormat, const N: usize> IntoExportFormats for [F; N] {
    fn into_export_formats(self) -> Vec<Arc<dyn ExportFormat>> {
        self.into_iter()
            .map(|format| Arc::new(format) as Arc<dyn ExportFormat>)
            .collect()
    }
}

macro_rules! tuple_export_formats {
    ($($f:ident),+) => {
        impl<$($f: ExportFormat),+> IntoExportFormats for ($($f,)+) {
            fn into_export_formats(self) -> Vec<Arc<dyn ExportFormat>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($f,)+) = self;
                vec![$(Arc::new($f) as Arc<dyn ExportFormat>),+]
            }
        }
    };
}

crate::form::tuples!(tuple_export_formats);
