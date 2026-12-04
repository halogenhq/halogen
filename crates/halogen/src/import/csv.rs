//! CSV as RFC 4180 reads it, as spreadsheets save it: cells separated by commas, quoted when they hold
//! a comma, a quote or a line break, with lines ended by CRLF or LF.

/// The rows of `text`, each a list of its cells, without a byte order mark and without the blank
/// lines. `None` when a quoted cell never ends, as in a file that was cut short.
pub(crate) fn parse(text: &str) -> Option<Vec<Vec<String>>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (mut rows, mut row, mut cell) = (Vec::new(), Vec::new(), String::new());
    let (mut quoted, mut chars) = (false, text.chars().peekable());
    let mut end_row = |row: &mut Vec<String>, cell: &mut String| {
        row.push(std::mem::take(cell));
        let row = std::mem::take(row);
        if row.iter().any(|cell| !cell.trim().is_empty()) {
            rows.push(row);
        }
    };
    while let Some(char) = chars.next() {
        match char {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            '"' if quoted => quoted = false,
            '"' if cell.is_empty() => quoted = true,
            ',' if !quoted => row.push(std::mem::take(&mut cell)),
            '\r' if !quoted && chars.peek() == Some(&'\n') => {}
            '\n' if !quoted => end_row(&mut row, &mut cell),
            char => cell.push(char),
        }
    }
    if quoted {
        return None;
    }
    if !cell.is_empty() || !row.is_empty() {
        end_row(&mut row, &mut cell);
    }
    Some(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(text: &str) -> Vec<Vec<String>> {
        parse(text).expect("the file parses")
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
    fn a_file_cut_inside_a_quoted_cell_does_not_parse() {
        assert_eq!(parse("Title\n\"unfinished"), None);
    }
}
