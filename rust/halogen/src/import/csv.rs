// RFC 4180, as spreadsheets in any locale save it: other separators, UTF-16 and a legacy encoding. The csv crate always
// finds some parse, and an import can't write a guess, so this reads the file itself, by the cases of
// `conformance/vectors/csv-files.json`.

use std::borrow::Cow;

use encoding_rs::{Encoding, UTF_8, WINDOWS_1252, WINDOWS_1258, X_USER_DEFINED};
use unicode_normalization::UnicodeNormalization;

use super::{Caps, Refused};
use crate::export::csv::unprotect;

const SEPARATORS: [char; 4] = [',', ';', '\t', '|'];

// Without a byte order mark, a file that doesn't decode as UTF-8 is in `legacy`, or else Windows-1252, as Excel saves a
// CSV file on Windows. A cap fails before the rest is read.
pub(crate) fn read(
    bytes: &[u8],
    legacy: Option<&'static Encoding>,
    header_offset: usize,
    caps: Caps,
) -> Result<Vec<Vec<String>>, Refused> {
    let text = decode(bytes, legacy)?;
    let separator = separator(&text, header_offset);
    let (mut rows, mut row, mut cell, mut quotes) = (Vec::new(), Vec::new(), String::new(), Quotes::None);
    let mut chars = text.chars().peekable();
    while let Some(char) = chars.next() {
        let next = chars.peek().copied();
        match char {
            '\r' if next == Some('\n') => {}
            '\r' if next.is_none() && quotes != Quotes::Open => {}
            '"' if quotes == Quotes::Open && next == Some('"') => {
                cell.push('"');
                chars.next();
                caps.check_cell(&cell, rows.len())?;
            }
            '"' if quotes == Quotes::Open => quotes = Quotes::Closed,
            '"' if quotes == Quotes::None && cell.is_empty() => quotes = Quotes::Open,
            char if char == separator && quotes != Quotes::Open => {
                quotes = Quotes::None;
                row.push(std::mem::take(&mut cell));
                caps.check_columns(row.len() + 1)?;
            }
            '\n' if quotes != Quotes::Open => {
                quotes = Quotes::None;
                end_row(&mut rows, &mut row, &mut cell, caps)?;
            }
            _ if quotes == Quotes::Closed => return Err(Refused::Unreadable),
            char => {
                cell.push(char);
                caps.check_cell(&cell, rows.len())?;
            }
        }
    }
    if quotes == Quotes::Open {
        return Err(Refused::Unreadable);
    }
    if !cell.is_empty() || !row.is_empty() {
        end_row(&mut rows, &mut row, &mut cell, caps)?;
    }
    Ok(rows)
}

// The quotes around the cell being read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Quotes {
    None,
    Open,
    Closed,
}

fn end_row(rows: &mut Vec<Vec<String>>, row: &mut Vec<String>, cell: &mut String, caps: Caps) -> Result<(), Refused> {
    row.push(std::mem::take(cell));
    let mut row = std::mem::take(row);
    row.iter_mut().for_each(unprotect);
    if row.iter().any(|cell| !cell.trim().is_empty()) {
        caps.check_row(rows.len())?;
        rows.push(row);
    }
    Ok(())
}

// The legacy encoding of the WHATWG Encoding Standard whose name is `name`. Those of UTF-8 and UTF-16 need no name, and
// one that doesn't hold ASCII as it is, as ISO-2022-JP, can't be told from UTF-8.
pub(crate) fn encoding(name: &str) -> Option<&'static Encoding> {
    Encoding::for_label(name.as_bytes()).filter(|encoding| {
        encoding.name().eq_ignore_ascii_case(name)
            && encoding.is_ascii_compatible()
            && ![UTF_8, X_USER_DEFINED].contains(encoding)
    })
}

fn decode<'a>(bytes: &'a [u8], legacy: Option<&'static Encoding>) -> Result<Cow<'a, str>, Refused> {
    let (encoding, mark) = match (Encoding::for_bom(bytes), legacy) {
        (Some(found), _) => found,
        (None, _) if std::str::from_utf8(bytes).is_ok() => (UTF_8, 0),
        (None, Some(legacy)) => {
            let text = legacy.decode_without_bom_handling_and_without_replacement(bytes);
            let text = text.ok_or(Refused::Unreadable)?;
            // It writes a letter's tone mark apart from the letter.
            return Ok(if legacy == WINDOWS_1258 {
                text.nfc().collect()
            } else {
                text
            });
        }
        (None, None) => (WINDOWS_1252, 0),
    };
    Ok(encoding.decode_without_bom_handling(&bytes[mark..]).0)
}

fn separator(text: &str, header_offset: usize) -> char {
    let mut counts = [0usize; SEPARATORS.len()];
    let (mut line, mut is_blank, mut starts_cell, mut quoted) = (0, true, true, false);
    for char in text.chars() {
        match char {
            '"' if quoted || starts_cell => {
                quoted = !quoted;
                is_blank = false;
                // The second of two quotes opens the cell again.
                starts_cell = !quoted;
            }
            '\n' | '\r' if !quoted => {
                if !is_blank {
                    if line == header_offset {
                        break;
                    }
                    line += 1;
                }
                (is_blank, starts_cell) = (true, true);
            }
            char if !quoted => {
                is_blank &= char.is_whitespace();
                let separator = SEPARATORS.iter().position(|separator| *separator == char);
                starts_cell = separator.is_some();
                if line == header_offset
                    && let Some(index) = separator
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
    use crate::export::csv::{line, protect};

    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct File {
        name: String,
        text: String,
        #[serde(default)]
        header_offset: usize,
        rows: Option<Vec<Vec<String>>>,
    }

    #[test]
    fn a_file_reads_as_every_language_reads_it() {
        #[derive(serde::Deserialize)]
        struct Files {
            cases: Vec<File>,
        }
        let files: Files = serde_json::from_str(include_str!("../../../../conformance/vectors/csv-files.json"))
            .expect("the vector is JSON");
        assert!(!files.cases.is_empty());
        for file in files.cases {
            assert_eq!(
                read(file.text.as_bytes(), None, file.header_offset, Caps::NONE),
                file.rows.ok_or(Refused::Unreadable),
                "{}",
                file.name
            );
        }
    }

    #[test]
    fn a_cell_that_an_export_wrote_reads_as_its_text() {
        #[derive(serde::Deserialize)]
        struct Cell {
            text: String,
            written: String,
        }
        #[derive(serde::Deserialize)]
        struct Cells {
            cases: Vec<Cell>,
        }
        let cells: Cells = serde_json::from_str(include_str!("../../../../conformance/vectors/csv-cells.json"))
            .expect("the vector is JSON");
        assert!(!cells.cases.is_empty());
        for Cell { text, written } in cells.cases {
            assert_eq!(protect(text.as_str().into()), written, "{text:?}");
            let file = format!(
                "Cell,Note\r\n{}",
                line([(text.as_str().into(), true), ("note".into(), true)])
            );
            assert_eq!(
                read(file.as_bytes(), None, 0, Caps::NONE).unwrap()[1],
                [text, "note".to_owned()]
            );
        }
    }

    #[test]
    fn a_spreadsheets_encoding_reads_as_its_text() {
        let windows_1252 = b"Name;City\nH\xe9l\xe8ne;Z\xfcrich\n";
        assert_eq!(
            read(windows_1252, None, 0, Caps::NONE).unwrap()[1],
            ["Hélène", "Zürich"]
        );
        let mut utf_16 = vec![0xff, 0xfe];
        utf_16.extend("Name\nHélène".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(
            read(&utf_16, None, 0, Caps::NONE).unwrap(),
            [vec!["Name"], vec!["Hélène"]]
        );
    }

    #[test]
    fn a_file_decodes_as_every_language_decodes_it() {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Case {
            name: String,
            csv_encoding: Option<String>,
            bytes: String,
            text: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct Cases {
            encodings: Vec<Case>,
            refused: Vec<String>,
            files: Vec<Case>,
        }
        let cases: Cases = serde_json::from_str(include_str!("../../../../conformance/vectors/csv-encodings.json"))
            .expect("the vector is JSON");
        let named = cases.encodings.into_iter().map(|case| Case {
            csv_encoding: Some(case.name.clone()),
            ..case
        });
        for case in named.chain(cases.files) {
            let legacy = case
                .csv_encoding
                .map(|name| encoding(&name).unwrap_or_else(|| panic!("{name}")));
            let text = decode(&hex::decode(case.bytes).unwrap(), legacy).map(Cow::into_owned);
            assert_eq!(text, case.text.ok_or(Refused::Unreadable), "{}", case.name);
        }
        for name in cases.refused {
            assert_eq!(encoding(&name), None, "{name}");
        }
    }

    #[test]
    fn a_file_is_refused_at_the_first_cap_that_it_reaches() {
        let caps = Caps {
            rows: 2,
            columns: 3,
            cell_bytes: 8,
        };
        assert_eq!(read(b"a,b,c\n1,2,3", None, 0, caps).map(|rows| rows.len()), Ok(2));
        assert_eq!(read(b"a\n1\n2", None, 0, caps), Err(Refused::TooManyRows));
        assert_eq!(read(b"a,b,c,d", None, 0, caps), Err(Refused::TooManyColumns));
        assert_eq!(
            read(&b",".repeat(16 << 20), None, 0, caps),
            Err(Refused::TooManyColumns)
        );
        assert_eq!(read(b"a\nnine char", None, 0, caps), Err(Refused::CellTooLong(2)));
        let quotes = format!("a\n\"{}\"", "\"\"".repeat(9));
        assert_eq!(read(quotes.as_bytes(), None, 0, caps), Err(Refused::CellTooLong(2)));
    }
}
