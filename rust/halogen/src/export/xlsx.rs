// `rust_xlsxwriter`'s constant memory mode writes each row to a temporary file. A cell holds text or a number, never a
// formula, so `=1+1` stays text (D12).

use std::path::Path;

use laravel::storage::Bytes;
use laravel::stream::Stream;
use rust_xlsxwriter::{Format, Workbook, XlsxError};
use serde_json::{Number, Value};

use super::format::ExportedColumn;

const MAX_CELL_LENGTH: usize = 32_767;

const MAX_ROWS: u32 = 1_048_576;

// The largest that a cell's 64-bit float holds exactly.
const MAX_EXACT_INTEGER: u64 = 1 << 53;

// Rows beyond what a sheet holds go on in another sheet, with the same header, so that none is lost.
pub(crate) struct Writer {
    workbook: Workbook,
    columns: Vec<ExportedColumn>,
    rows_per_sheet: u32,
    sheet: usize,
    row: u32,
}

impl Writer {
    pub(crate) fn new(columns: Vec<ExportedColumn>) -> laravel::Result<Self> {
        Self::with_rows_per_sheet(columns, MAX_ROWS - 1).map_err(failed)
    }

    fn with_rows_per_sheet(columns: Vec<ExportedColumn>, rows_per_sheet: u32) -> Result<Self, XlsxError> {
        let mut writer = Self {
            workbook: Workbook::new(),
            columns,
            rows_per_sheet,
            sheet: 0,
            row: 0,
        };
        writer.add_sheet()?;
        Ok(writer)
    }

    pub(crate) fn push(&mut self, cells: Vec<Value>) -> laravel::Result<()> {
        self.write(cells).map_err(failed)
    }

    pub(crate) fn save(mut self, path: &Path) -> laravel::Result<()> {
        self.workbook.save(path).map_err(failed)
    }

    fn write(&mut self, cells: Vec<Value>) -> Result<(), XlsxError> {
        if self.row == self.rows_per_sheet {
            self.add_sheet()?;
        }
        self.row += 1;
        let (row, sheet) = (self.row, self.workbook.worksheet_from_index(self.sheet)?);
        for ((column, shown), cell) in (0..).zip(&self.columns).zip(cells) {
            match cell {
                Value::Number(number) => match exact(&number) {
                    Some(number) => sheet.write_number(row, column, number)?,
                    None => sheet.write_string(row, column, number.to_string())?,
                },
                Value::String(text) => match decimal(&text).filter(|_| shown.is_numeric) {
                    Some(number) => sheet.write_number(row, column, number)?,
                    None => sheet.write_string(row, column, cut(&text))?,
                },
                Value::Null => sheet,
                cell => sheet.write_string(row, column, cut(&cell.to_string()))?,
            };
        }
        Ok(())
    }

    fn add_sheet(&mut self) -> Result<(), XlsxError> {
        let bold = Format::new().set_bold();
        let sheet = self.workbook.add_worksheet_with_constant_memory()?;
        for (column, shown) in (0..).zip(&self.columns) {
            sheet.write_string_with_format(0, column, cut(&shown.label), &bold)?;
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

// A larger integer, such as an identifier, would round, so it stays text.
fn exact(number: &Number) -> Option<f64> {
    match (number.as_u64(), number.as_i64()) {
        (Some(integer), _) => (integer <= MAX_EXACT_INTEGER).then_some(integer as f64),
        (None, Some(integer)) => (integer.unsigned_abs() <= MAX_EXACT_INTEGER).then_some(integer as f64),
        (None, None) => number.as_f64(),
    }
}

// The number of a text such as "12.00", unless a cell would round it.
fn decimal(text: &str) -> Option<f64> {
    let places = text.split_once('.').map_or(0, |(_, decimals)| decimals.len());
    // More digits than a `Decimal` has are no amount.
    let number: f64 = text.parse().ok().filter(|_| text.len() <= 32)?;
    (number.is_finite() && format!("{number:.places$}") == text).then_some(number)
}

fn cut(text: &str) -> &str {
    match text.char_indices().nth(MAX_CELL_LENGTH) {
        Some((end, _)) => &text[..end],
        None => text,
    }
}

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

    fn workbook(headers: &[&str], rows: impl IntoIterator<Item = Vec<Value>>, rows_per_sheet: u32) -> Vec<u8> {
        let columns = headers.iter().map(|header| ExportedColumn {
            name: (*header).to_owned(),
            label: (*header).to_owned(),
            is_protected: true,
            is_numeric: header.starts_with("Fee"),
        });
        let mut writer = Writer::with_rows_per_sheet(columns.collect(), rows_per_sheet).unwrap();
        for row in rows {
            writer.push(row).unwrap();
        }
        let file = tempfile::NamedTempFile::new().unwrap();
        writer.save(file.path()).unwrap();
        std::fs::read(file.path()).unwrap()
    }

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
    fn an_amount_with_its_decimals_is_a_number() {
        let rows = [
            vec![json!("007"), json!("19.90")],
            vec![json!("1.50"), json!("19.90 USD")],
        ];
        let book = workbook(&["Code", "Fee (USD)"], rows, MAX_ROWS - 1);
        let mut book: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(book)).unwrap();
        let sheet = calamine::Reader::worksheet_range_at(&mut book, 0).unwrap().unwrap();
        let cell = |row, column| sheet.get_value((row, column)).cloned().unwrap();
        assert_eq!(cell(1, 1), calamine::Data::Float(19.9));
        assert_eq!(cell(2, 1), calamine::Data::String("19.90 USD".into()));
        assert_eq!(cell(1, 0), calamine::Data::String("007".into()));
        assert_eq!(cell(2, 0), calamine::Data::String("1.50".into()));
        assert_eq!(decimal("9007199254740993.00"), None);
        assert_eq!(decimal("1234567890.123456789"), None);
        assert_eq!(decimal("inf"), None);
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
