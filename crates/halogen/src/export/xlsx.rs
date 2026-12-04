//! An Excel workbook, written with `rust_xlsxwriter`. Its cells hold text and numbers, never formulas,
//! so a cell such as `=1+1` stays the text it is, without the CSV file's quote (D12).

use rust_xlsxwriter::{Format, Workbook, XlsxError};
use serde_json::{Number, Value};

/// The most characters that a cell of a workbook holds: a longer text is cut.
const MAX_CELL_LENGTH: usize = 32_767;

/// The most rows that a sheet holds, with its header.
const MAX_ROWS: u32 = 1_048_576;

/// The largest integer that a cell's number, a 64-bit float, holds exactly.
const MAX_EXACT_INTEGER: u64 = 1 << 53;

/// The workbook of `headers`, in bold above the frozen first row, and `rows`, whose cells are numbers
/// or text. Rows beyond what a sheet holds go on in another sheet, with the same header, so that none
/// is lost.
pub(crate) fn workbook(headers: &[String], rows: impl IntoIterator<Item = Vec<Value>>) -> laravel::Result<Vec<u8>> {
    write(headers, rows, MAX_ROWS - 1)
        .map_err(|error| laravel::Error::msg(format!("the export's workbook can't be written: {error}")))
}

fn write(
    headers: &[String],
    rows: impl IntoIterator<Item = Vec<Value>>,
    rows_per_sheet: u32,
) -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    let bold = Format::new().set_bold();
    let mut rows = rows.into_iter().peekable();
    loop {
        let sheet = workbook.add_worksheet();
        for (column, header) in (0..).zip(headers) {
            sheet.write_string_with_format(0, column, cut(header), &bold)?;
        }
        sheet.set_freeze_panes(1, 0)?;
        for (row, cells) in (1..=rows_per_sheet).zip(rows.by_ref()) {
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
        }
        if rows.peek().is_none() {
            break;
        }
    }
    workbook.save_to_buffer()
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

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
        let headers = ["Email".to_owned(), "Fee (VND)".to_owned()];
        let rows = [
            vec![json!("ann@example.com"), json!(1_500_000)],
            vec![json!("=1+1"), Value::Null],
        ];
        let bytes = workbook(&headers, rows).unwrap();
        assert_eq!(&bytes[..2], b"PK");
        assert_eq!(sheets(&bytes), 1);
    }

    #[test]
    fn rows_beyond_what_a_sheet_holds_go_on_in_another_sheet() {
        let headers = ["Email".to_owned()];
        let rows = |count: usize| (0..count).map(|row| vec![json!(format!("reader{row}@example.com"))]);
        assert_eq!(sheets(&write(&headers, rows(0), 2).unwrap()), 1);
        assert_eq!(sheets(&write(&headers, rows(2), 2).unwrap()), 1);
        assert_eq!(sheets(&write(&headers, rows(3), 2).unwrap()), 2);
        assert_eq!(sheets(&write(&headers, rows(5), 2).unwrap()), 3);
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
