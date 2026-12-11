//! An Excel workbook, written with `rust_xlsxwriter` in its constant memory mode: each row goes to a
//! temporary file as it is written, so a workbook of a million rows takes the memory of one. Its
//! cells hold text and numbers, never formulas, so a cell such as `=1+1` stays the text it is,
//! without the CSV file's quote (D12).

use std::path::Path;

use laravel::storage::Bytes;
use laravel::stream::Stream;
use rust_xlsxwriter::{Format, Workbook, XlsxError};
use serde_json::{Number, Value};

/// The most characters that a cell of a workbook holds: a longer text is cut.
const MAX_CELL_LENGTH: usize = 32_767;

/// The most rows that a sheet holds, with its header.
const MAX_ROWS: u32 = 1_048_576;

/// The largest integer that a cell's number, a 64-bit float, holds exactly.
const MAX_EXACT_INTEGER: u64 = 1 << 53;

/// A workbook that takes its rows one at a time, under `headers` in bold above the frozen first row
/// of each sheet. Rows beyond what a sheet holds go on in another sheet, with the same header, so
/// that none is lost.
pub(crate) struct Writer {
    workbook: Workbook,
    headers: Vec<String>,
    rows_per_sheet: u32,
    sheet: usize,
    row: u32,
}

impl Writer {
    /// The workbook of `headers`, whose first sheet holds the header alone.
    pub(crate) fn new(headers: Vec<String>) -> laravel::Result<Self> {
        Self::with_rows_per_sheet(headers, MAX_ROWS - 1).map_err(failed)
    }

    fn with_rows_per_sheet(headers: Vec<String>, rows_per_sheet: u32) -> Result<Self, XlsxError> {
        let mut writer = Self {
            workbook: Workbook::new(),
            headers,
            rows_per_sheet,
            sheet: 0,
            row: 0,
        };
        writer.add_sheet()?;
        Ok(writer)
    }

    /// Writes the row `cells`, whose cells are numbers or text, below the rows before it.
    pub(crate) fn push(&mut self, cells: Vec<Value>) -> laravel::Result<()> {
        self.write(cells).map_err(failed)
    }

    /// Saves the workbook to the file `path`.
    pub(crate) fn save(mut self, path: &Path) -> laravel::Result<()> {
        self.workbook.save(path).map_err(failed)
    }

    fn write(&mut self, cells: Vec<Value>) -> Result<(), XlsxError> {
        if self.row == self.rows_per_sheet {
            self.add_sheet()?;
        }
        self.row += 1;
        let (row, sheet) = (self.row, self.workbook.worksheet_from_index(self.sheet)?);
        for (column, cell) in (0..).zip(cells) {
            match cell {
                Value::Number(number) => match exact(&number) {
                    Some(number) => sheet.write_number(row, column, number)?,
                    None => sheet.write_string(row, column, number.to_string())?,
                },
                Value::String(text) => sheet.write_string(row, column, cut(&text))?,
                Value::Null => sheet,
                cell => sheet.write_string(row, column, cut(&cell.to_string()))?,
            };
        }
        Ok(())
    }

    fn add_sheet(&mut self) -> Result<(), XlsxError> {
        let bold = Format::new().set_bold();
        let sheet = self.workbook.add_worksheet_with_constant_memory()?;
        for (column, header) in (0..).zip(&self.headers) {
            sheet.write_string_with_format(0, column, cut(header), &bold)?;
        }
        sheet.set_freeze_panes(1, 0)?;
        self.sheet = self.workbook.worksheets().len() - 1;
        self.row = 0;
        Ok(())
    }
}

fn failed(error: XlsxError) -> laravel::Error {
    laravel::Error::msg(format!("the export's workbook can't be written: {error}"))
}

/// `number` as a cell's number, when the cell holds it exactly: a larger integer, such as an
/// identifier, would round, so it stays text.
fn exact(number: &Number) -> Option<f64> {
    match (number.as_u64(), number.as_i64()) {
        (Some(integer), _) => (integer <= MAX_EXACT_INTEGER).then_some(integer as f64),
        (None, Some(integer)) => (integer.unsigned_abs() <= MAX_EXACT_INTEGER).then_some(integer as f64),
        (None, None) => number.as_f64(),
    }
}

/// `text`, cut to the most characters that a cell holds.
fn cut(text: &str) -> &str {
    match text.char_indices().nth(MAX_CELL_LENGTH) {
        Some((end, _)) => &text[..end],
        None => text,
    }
}

/// The bytes of `file`, 64 KiB at a time.
pub(crate) fn read_file(mut file: std::fs::File) -> impl Stream<Item = std::io::Result<Bytes>> + Send + 'static {
    use std::io::Read;
    laravel::stream::iter(std::iter::from_fn(move || {
        let mut buffer = vec![0; 1 << 16];
        match file.read(&mut buffer) {
            Ok(0) => None,
            Ok(read) => {
                buffer.truncate(read);
                Some(Ok(Bytes::from(buffer)))
            }
            Err(error) => Some(Err(error)),
        }
    }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The workbook of `headers` and `rows`, at most `rows_per_sheet` rows a sheet, as its bytes.
    fn workbook(headers: &[&str], rows: impl IntoIterator<Item = Vec<Value>>, rows_per_sheet: u32) -> Vec<u8> {
        let headers = headers.iter().map(|header| (*header).to_owned()).collect();
        let mut writer = Writer::with_rows_per_sheet(headers, rows_per_sheet).unwrap();
        for row in rows {
            writer.push(row).unwrap();
        }
        let file = tempfile::NamedTempFile::new().unwrap();
        writer.save(file.path()).unwrap();
        std::fs::read(file.path()).unwrap()
    }

    /// How many sheets the workbook `bytes` has: a zip archive keeps its files' names as they are.
    fn sheets(bytes: &[u8]) -> usize {
        (1..)
            .take_while(|sheet| {
                let name = format!("xl/worksheets/sheet{sheet}.xml");
                bytes.windows(name.len()).any(|window| window == name.as_bytes())
            })
            .count()
    }

    #[test]
    fn a_workbook_is_a_zip_archive_of_its_cells() {
        let rows = [
            vec![json!("ann@example.com"), json!(1_500_000)],
            vec![json!("=1+1"), Value::Null],
        ];
        let bytes = workbook(&["Email", "Fee (VND)"], rows, MAX_ROWS - 1);
        assert_eq!(&bytes[..2], b"PK");
        assert_eq!(sheets(&bytes), 1);
    }

    #[test]
    fn rows_beyond_what_a_sheet_holds_go_on_in_another_sheet() {
        let rows = |count: usize| (0..count).map(|row| vec![json!(format!("reader{row}@example.com"))]);
        assert_eq!(sheets(&workbook(&["Email"], rows(0), 2)), 1);
        assert_eq!(sheets(&workbook(&["Email"], rows(2), 2)), 1);
        assert_eq!(sheets(&workbook(&["Email"], rows(3), 2)), 2);
        assert_eq!(sheets(&workbook(&["Email"], rows(5), 2)), 3);
    }

    #[test]
    fn an_integer_that_a_number_cell_would_round_stays_text() {
        let number = |value: Value| match value {
            Value::Number(number) => exact(&number),
            _ => unreachable!(),
        };
        assert_eq!(number(json!(1_500_000)), Some(1_500_000.0));
        assert_eq!(number(json!(-2.5)), Some(-2.5));
        assert_eq!(number(json!(9_007_199_254_740_992_u64)), Some(9_007_199_254_740_992.0));
        assert_eq!(number(json!(9_007_199_254_740_993_u64)), None);
        assert_eq!(number(json!(-9_007_199_254_740_993_i64)), None);
        assert_eq!(number(json!(u64::MAX)), None);
    }

    #[test]
    fn a_long_text_is_cut_to_what_a_cell_holds() {
        let long = "é".repeat(MAX_CELL_LENGTH + 5);
        assert_eq!(cut(&long).chars().count(), MAX_CELL_LENGTH);
        assert_eq!(cut("short"), "short");
    }
}
