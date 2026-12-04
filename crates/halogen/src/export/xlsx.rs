//! An Excel workbook of one sheet, written with `rust_xlsxwriter`. Its cells hold text and numbers,
//! never formulas, so a cell such as `=1+1` stays the text it is, without the CSV file's quote (D12).

use rust_xlsxwriter::{Format, Workbook, XlsxError};
use serde_json::Value;

/// The most characters that a cell of a workbook holds: a longer text is cut.
const MAX_CELL_LENGTH: usize = 32_767;

/// The most rows that a sheet holds, with its header.
const MAX_ROWS: usize = 1_048_576;

/// The workbook of `headers`, in bold above the frozen first row, and `rows`, whose cells are numbers
/// or text.
pub(crate) fn workbook(headers: &[String], rows: impl IntoIterator<Item = Vec<Value>>) -> laravel::Result<Vec<u8>> {
    write(headers, rows)
        .map_err(|error| laravel::Error::msg(format!("the export's workbook can't be written: {error}")))
}

fn write(headers: &[String], rows: impl IntoIterator<Item = Vec<Value>>) -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    let bold = Format::new().set_bold();
    for (column, header) in (0..).zip(headers) {
        sheet.write_string_with_format(0, column, cut(header), &bold)?;
    }
    sheet.set_freeze_panes(1, 0)?;
    for (row, cells) in (1..).zip(rows.into_iter().take(MAX_ROWS - 1)) {
        for (column, cell) in (0..).zip(cells) {
            match cell {
                Value::Number(number) => match number.as_f64() {
                    Some(number) => sheet.write_number(row, column, number)?,
                    None => sheet.write_string(row, column, number.to_string())?,
                },
                Value::String(text) => sheet.write_string(row, column, cut(&text))?,
                Value::Null => sheet,
                cell => sheet.write_string(row, column, cut(&cell.to_string()))?,
            };
        }
    }
    workbook.save_to_buffer()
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

    #[test]
    fn a_workbook_is_a_zip_archive_of_its_cells() {
        let headers = ["Email".to_owned(), "Fee (VND)".to_owned()];
        let rows = [
            vec![json!("ann@example.com"), json!(1_500_000)],
            vec![json!("=1+1"), Value::Null],
        ];
        let bytes = workbook(&headers, rows).unwrap();
        assert_eq!(&bytes[..2], b"PK");
    }

    #[test]
    fn a_long_text_is_cut_to_what_a_cell_holds() {
        let long = "é".repeat(MAX_CELL_LENGTH + 5);
        assert_eq!(cut(&long).chars().count(), MAX_CELL_LENGTH);
        assert_eq!(cut("short"), "short");
    }
}
