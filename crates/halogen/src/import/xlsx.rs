//! The first sheet of an Excel workbook, read cell by cell with calamine, so that a cap stops it
//! before it reads the rest.

use std::io::Cursor;

use calamine::{DataRef, Reader, Xlsx, open_workbook_from_rs};

use super::{Caps, Refused};

/// The rows of the first sheet of the workbook `bytes`, each a list of its cells as text, without the
/// blank rows, within `caps`. A number reads as a spreadsheet shows it, without a trailing `.0`, a
/// date as `2026-12-07`, a date and time as `2026-12-07 09:30:00`, and a formula as its last result.
pub(crate) fn read(bytes: &[u8], caps: Caps) -> Result<Vec<Vec<String>>, Refused> {
    let mut workbook: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes)).map_err(|_| Refused::Unreadable)?;
    let sheet = workbook.sheet_names().into_iter().next().ok_or(Refused::Unreadable)?;
    let mut cells = workbook
        .worksheet_cells_reader(&sheet)
        .map_err(|_| Refused::Unreadable)?;
    let mut sheet_rows: Vec<(u32, Vec<String>)> = Vec::new();
    while let Some(cell) = cells.next_cell().map_err(|_| Refused::Unreadable)? {
        let text = text(cell.get_value());
        if text.trim().is_empty() {
            continue;
        }
        let (row, column) = cell.get_position();
        let column = usize::try_from(column).map_err(|_| Refused::TooManyColumns)?;
        caps.check_columns(column + 1)?;
        if sheet_rows.last().is_none_or(|(last, _)| *last != row) {
            caps.check_row(sheet_rows.len())?;
            sheet_rows.push((row, Vec::new()));
        }
        caps.check_cell(&text, sheet_rows.len() - 1)?;
        let (_, cells) = sheet_rows.last_mut().expect("a row was pushed");
        cells.resize(column, String::new());
        cells.push(text);
    }
    Ok(sheet_rows.into_iter().map(|(_, cells)| cells).collect())
}

/// A cell's value as the text that a CSV file of the sheet would hold.
fn text(value: &DataRef<'_>) -> String {
    match value {
        DataRef::String(text) | DataRef::DateTimeIso(text) | DataRef::DurationIso(text) => text.clone(),
        DataRef::SharedString(text) => (*text).to_owned(),
        DataRef::Int(number) => number.to_string(),
        DataRef::Float(number) if number.fract() == 0.0 && number.abs() < 1e15 => format!("{number:.0}"),
        DataRef::Float(number) => number.to_string(),
        DataRef::Bool(value) => value.to_string(),
        DataRef::DateTime(date) => {
            let (year, month, day, hour, minute, second, _) = date.to_ymd_hms_milli();
            match (hour, minute, second) {
                (0, 0, 0) => format!("{year:04}-{month:02}-{day:02}"),
                _ => format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}"),
            }
        }
        DataRef::Error(_) | DataRef::Empty => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};

    use super::*;

    fn workbook(write: impl FnOnce(&mut rust_xlsxwriter::Worksheet)) -> Vec<u8> {
        let mut workbook = Workbook::new();
        write(workbook.add_worksheet());
        workbook.add_worksheet().write_string(0, 0, "Another sheet").unwrap();
        workbook.save_to_buffer().unwrap()
    }

    #[test]
    fn the_first_sheet_reads_as_rows_of_text() {
        let bytes = workbook(|sheet| {
            sheet.write_string(0, 0, "Email").unwrap();
            sheet.write_string(0, 2, "Signed up").unwrap();
            sheet.write_string(2, 0, "ann@example.com").unwrap();
            sheet.write_number(2, 1, 42.0).unwrap();
            let date = ExcelDateTime::from_ymd(2026, 12, 7).unwrap();
            sheet
                .write_datetime_with_format(2, 2, &date, &Format::new().set_num_format("dd/mm/yyyy"))
                .unwrap();
            sheet.write_number(3, 1, 2.5).unwrap();
        });
        assert_eq!(
            read(&bytes, Caps::NONE).unwrap(),
            [
                vec!["Email", "", "Signed up"],
                vec!["ann@example.com", "42", "2026-12-07"],
                vec!["", "2.5"]
            ]
        );
    }

    #[test]
    fn a_sheet_is_refused_at_the_first_cap_that_it_reaches() {
        let caps = Caps {
            rows: 1,
            columns: 2,
            cell_bytes: 4,
        };
        let wide = workbook(|sheet| {
            sheet.write_string(0, 2, "C").unwrap();
        });
        assert_eq!(read(&wide, caps), Err(Refused::TooManyColumns));
        let long = workbook(|sheet| {
            sheet.write_string(0, 0, "Email").unwrap();
        });
        assert_eq!(read(&long, caps), Err(Refused::CellTooLong(1)));
        let tall = workbook(|sheet| {
            sheet.write_string(0, 0, "A").unwrap();
            sheet.write_string(1, 0, "B").unwrap();
        });
        assert_eq!(read(&tall, caps), Err(Refused::TooManyRows));
        assert_eq!(read(b"not a workbook", caps), Err(Refused::Unreadable));
    }
}
