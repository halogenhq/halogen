//! CSV as RFC 4180 reads it, as spreadsheets save it: cells separated by commas, or by the semicolons,
//! tabs or bars of a spreadsheet in another locale, quoted when they hold the separator, a quote or a
//! line break, with lines ended by CRLF or LF, in UTF-8, UTF-16 or Windows-1252.

use encoding_rs::{Encoding, UTF_8, WINDOWS_1252};

use super::{Caps, Refused};

/// The separators that a spreadsheet saves between cells, which the header line tells apart.
const SEPARATORS: [char; 4] = [',', ';', '\t', '|'];

/// The rows of the file `bytes`, each a list of its cells, without the blank lines, within `caps`.
///
/// A byte order mark tells UTF-8 and UTF-16 apart; a file without one is UTF-8 when it decodes as
/// UTF-8, and otherwise Windows-1252, as Excel saves a CSV file on Windows. The separator is the one
/// of [`SEPARATORS`] that the header holds most often, outside quotes: the line after the first
/// `header_offset` lines that aren't blank. Fails at the first cap that a row reaches, before it
/// reads the rest, and when a quoted cell never ends, as in a file that was cut short.
pub(crate) fn read(bytes: &[u8], header_offset: usize, caps: Caps) -> Result<Vec<Vec<String>>, Refused> {
    let text = decode(bytes);
    let separator = separator(&text, header_offset);
    let (mut rows, mut row, mut cell, mut quoted) = (Vec::new(), Vec::new(), String::new(), false);
    let mut chars = text.chars().peekable();
    while let Some(char) = chars.next() {
        match char {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
                caps.check_cell(&cell, rows.len())?;
            }
            '"' if quoted => quoted = false,
            '"' if cell.is_empty() => quoted = true,
            char if char == separator && !quoted => {
                row.push(std::mem::take(&mut cell));
                caps.check_columns(row.len() + 1)?;
            }
            '\r' if !quoted && chars.peek() == Some(&'\n') => {}
            '\n' if !quoted => end_row(&mut rows, &mut row, &mut cell, caps)?,
            char => {
                cell.push(char);
                caps.check_cell(&cell, rows.len())?;
            }
        }
    }
    if quoted {
        return Err(Refused::Unreadable);
    }
    if !cell.is_empty() || !row.is_empty() {
        end_row(&mut rows, &mut row, &mut cell, caps)?;
    }
    Ok(rows)
}

/// Ends `row` with `cell`, and keeps it among `rows` unless all its cells are blank.
fn end_row(rows: &mut Vec<Vec<String>>, row: &mut Vec<String>, cell: &mut String, caps: Caps) -> Result<(), Refused> {
    row.push(std::mem::take(cell));
    let row = std::mem::take(row);
    if row.iter().any(|cell| !cell.trim().is_empty()) {
        caps.check_row(rows.len())?;
        rows.push(row);
    }
    Ok(())
}

/// The text of `bytes`, decoded as its byte order mark says, or else as UTF-8 or Windows-1252.
fn decode(bytes: &[u8]) -> std::borrow::Cow<'_, str> {
    let (encoding, mark) = match Encoding::for_bom(bytes) {
        Some(found) => found,
        None if std::str::from_utf8(bytes).is_ok() => (UTF_8, 0),
        None => (WINDOWS_1252, 0),
    };
    encoding.decode_without_bom_handling(&bytes[mark..]).0
}

/// The separator that the header of `text`, below its first `header_offset` lines that aren't blank,
/// holds most often outside quotes, or a comma.
fn separator(text: &str, header_offset: usize) -> char {
    let mut counts = [0usize; SEPARATORS.len()];
    let (mut line, mut is_blank, mut quoted) = (0, true, false);
    for char in text.chars() {
        match char {
            '"' => {
                quoted = !quoted;
                is_blank = false;
            }
            '\n' | '\r' if !quoted => {
                if !is_blank {
                    if line == header_offset {
                        break;
                    }
                    line += 1;
                }
                is_blank = true;
            }
            char if !quoted => {
                is_blank &= char.is_whitespace();
                if line == header_offset
                    && let Some(index) = SEPARATORS.iter().position(|separator| *separator == char)
                {
                    counts[index] += 1;
                }
            }
            _ => {}
        }
    }
    let (index, count) = counts
        .iter()
        .enumerate()
        .max_by_key(|(index, count)| (**count, std::cmp::Reverse(*index)))
        .expect("there are separators");
    match count {
        0 => ',',
        _ => SEPARATORS[index],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(text: &str) -> Vec<Vec<String>> {
        read(text.as_bytes(), 0, Caps::NONE).expect("the file reads")
    }

    #[test]
    fn a_file_reads_as_rows_of_cells() {
        assert_eq!(
            rows("\u{feff}Email,Name\r\nann@example.com,Ann\r\n\r\nbob@example.com,\"Bob, Jr.\"\n"),
            [
                vec!["Email", "Name"],
                vec!["ann@example.com", "Ann"],
                vec!["bob@example.com", "Bob, Jr."]
            ]
        );
    }

    #[test]
    fn a_quoted_cell_keeps_its_quotes_and_line_breaks() {
        assert_eq!(
            rows("Title,Notes\n\"Say \"\"hi\"\"\",\"two\r\nlines\""),
            [vec!["Title", "Notes"], vec!["Say \"hi\"", "two\r\nlines"]]
        );
        assert_eq!(rows("a,\n"), [vec!["a", ""]]);
        assert_eq!(rows("a\"b\",c"), [vec!["a\"b\"", "c"]]);
    }

    #[test]
    fn a_file_cut_inside_a_quoted_cell_does_not_read() {
        assert_eq!(read(b"Title\n\"unfinished", 0, Caps::NONE), Err(Refused::Unreadable));
    }

    #[test]
    fn the_separator_is_the_one_that_the_header_holds_most() {
        assert_eq!(
            rows("Email;Name\nann@example.com;Ann, Jr."),
            [vec!["Email", "Name"], vec!["ann@example.com", "Ann, Jr."]]
        );
        assert_eq!(
            rows("Email\tName\nann@example.com\tAnn"),
            [vec!["Email", "Name"], vec!["ann@example.com", "Ann"]]
        );
        assert_eq!(rows("\"A;B\",C\nx,y"), [vec!["A;B", "C"], vec!["x", "y"]]);
        assert_eq!(rows("Email\nann@example.com"), [vec!["Email"], vec!["ann@example.com"]]);
        let titled = read(
            b"Sign-ups, December\r\n\r\nEmail;Name\r\nann@example.com;Ann",
            1,
            Caps::NONE,
        );
        assert_eq!(
            titled.unwrap()[1..],
            [vec!["Email", "Name"], vec!["ann@example.com", "Ann"]]
        );
    }

    #[test]
    fn a_spreadsheets_encoding_reads_as_its_text() {
        let windows_1252 = b"Name;City\nH\xe9l\xe8ne;Z\xfcrich\n";
        assert_eq!(read(windows_1252, 0, Caps::NONE).unwrap()[1], ["Hélène", "Zürich"]);
        let mut utf_16 = vec![0xff, 0xfe];
        utf_16.extend("Name\nHélène".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(read(&utf_16, 0, Caps::NONE).unwrap(), [vec!["Name"], vec!["Hélène"]]);
    }

    #[test]
    fn a_file_is_refused_at_the_first_cap_that_it_reaches() {
        let caps = Caps {
            rows: 2,
            columns: 3,
            cell_bytes: 8,
        };
        assert_eq!(read(b"a,b,c\n1,2,3", 0, caps).map(|rows| rows.len()), Ok(2));
        assert_eq!(read(b"a\n1\n2", 0, caps), Err(Refused::TooManyRows));
        assert_eq!(read(b"a,b,c,d", 0, caps), Err(Refused::TooManyColumns));
        assert_eq!(read(&b",".repeat(16 << 20), 0, caps), Err(Refused::TooManyColumns));
        assert_eq!(read(b"a\nnine char", 0, caps), Err(Refused::CellTooLong(2)));
        let quotes = format!("a\n\"{}\"", "\"\"".repeat(9));
        assert_eq!(read(quotes.as_bytes(), 0, caps), Err(Refused::CellTooLong(2)));
    }
}
