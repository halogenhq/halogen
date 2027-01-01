// Read cell by cell, so that a cap stops it before it reads the rest.

use std::io::Cursor;

use calamine::{DataRef, Reader, Xlsx, open_workbook_from_rs};
use zip::ZipArchive;

use super::{Caps, Refused};

// Refused before calamine opens it, as it reads the shared strings whole before the first cell.
pub(crate) fn read(bytes: &[u8], caps: Caps, unpacked: u64) -> Result<Vec<Vec<String>>, Refused> {
    check_unpacked(bytes, unpacked)?;
    let mut workbook: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes)).map_err(|_| Refused::Unreadable)?;
    let sheet = workbook.sheet_names().into_iter().next().ok_or(Refused::Unreadable)?;
    let mut cells = workbook
        .worksheet_cells_reader(&sheet)
        .map_err(|_| Refused::Unreadable)?;
    let mut sheet_rows: Vec<(u32, Vec<String>)> = Vec::new();
    // Many cells may show one shared string, which the archive holds once.
    let mut left = unpacked;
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
        left = left.checked_sub(text.len() as u64).ok_or(Refused::TooLargeUnpacked)?;
        let (_, cells) = sheet_rows.last_mut().expect("a row was pushed");
        cells.resize(column, String::new());
        cells.push(text);
    }
    Ok(sheet_rows.into_iter().map(|(_, cells)| cells).collect())
}

// `zip` fails a read past a file's declared size, so those sizes bound what calamine unpacks.
fn check_unpacked(bytes: &[u8], limit: u64) -> Result<(), Refused> {
    let archive = ZipArchive::new(Cursor::new(bytes)).map_err(|_| Refused::Unreadable)?;
    let mut total = 0u64;
    for index in 0..archive.len() {
        let file = archive.by_index_data(index).map_err(|_| Refused::Unreadable)?;
        total = total.saturating_add(file.size());
        if total > limit {
            return Err(Refused::TooLargeUnpacked);
        }
    }
    Ok(())
}

fn text(value: &DataRef<'_>) -> String {
    match value {
        DataRef::String(text) | DataRef::DateTimeIso(text) | DataRef::DurationIso(text) => text.clone(),
        DataRef::SharedString(text) => (*text).to_owned(),
        DataRef::Int(number) => number.to_string(),
        DataRef::Float(number) if number.fract() == 0.0 => format!("{number:.0}"),
        // A formula's 59.97 is 59.970000000000006 in the file, and a spreadsheet shows 15 digits.
        DataRef::Float(number) => format!("{number:.14e}").parse().unwrap_or(*number).to_string(),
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
            sheet.write_number(3, 2, 59.970000000000006).unwrap();
        });
        assert_eq!(
            read(&bytes, Caps::NONE, u64::MAX).unwrap(),
            [
                vec!["Email", "", "Signed up"],
                vec!["ann@example.com", "42", "2026-12-07"],
                vec!["", "2.5", "59.97"]
            ]
        );
    }

    #[test]
    fn a_sheet_is_refused_at_the_first_cap_that_it_reaches() {
        let caps = Caps { rows: 1, columns: 2 };
        let wide = workbook(|sheet| {
            sheet.write_string(0, 2, "C").unwrap();
        });
        assert_eq!(read(&wide, caps, u64::MAX), Err(Refused::TooManyColumns));
        let tall = workbook(|sheet| {
            sheet.write_string(0, 0, "A").unwrap();
            sheet.write_string(1, 0, "B").unwrap();
        });
        assert_eq!(read(&tall, caps, u64::MAX), Err(Refused::TooManyRows));
        assert_eq!(read(b"not a workbook", caps, u64::MAX), Err(Refused::Unreadable));
    }

    #[test]
    fn a_workbook_whose_shared_strings_unpack_past_the_cap_is_refused_before_they_are_read() {
        let strings: Vec<String> = ('a'..='h').map(|letter| letter.to_string().repeat(32_000)).collect();
        let bytes = workbook(|sheet| {
            for (row, text) in strings.iter().enumerate() {
                sheet.write_string(u32::try_from(row).unwrap(), 0, text).unwrap();
            }
        });
        assert!(bytes.len() < 64 << 10, "the workbook packs {} bytes", bytes.len());
        assert_eq!(read(&bytes, Caps::NONE, 128 << 10), Err(Refused::TooLargeUnpacked));
        assert_eq!(read(&bytes, Caps::NONE, u64::MAX).map(|rows| rows.len()), Ok(8));
    }

    #[test]
    fn the_text_of_every_cell_counts_as_unpacked() {
        let text = "a".repeat(32_000);
        let bytes = workbook(|sheet| {
            for row in 0..8 {
                sheet.write_string(row, 0, &text).unwrap();
            }
        });
        assert_eq!(read(&bytes, Caps::NONE, 128 << 10), Err(Refused::TooLargeUnpacked));
        assert_eq!(read(&bytes, Caps::NONE, 512 << 10).map(|rows| rows.len()), Ok(8));
    }
}
