//! CSV as RFC 4180 writes it, with each cell kept from running as a spreadsheet formula (D12).

use std::borrow::Cow;

/// The byte order mark that starts the file, without which Excel reads UTF-8 as its own code page
/// and garbles any text outside ASCII, such as Vietnamese.
pub(crate) const BOM: &str = "\u{feff}";

/// One line of the file: `cells`, separated by commas and ended by CRLF. Each cell is the text it
/// holds once [`protect`] has kept it from running as a formula, unless `protected` says its column
/// opted out.
pub(crate) fn line<'a>(cells: impl IntoIterator<Item = (Cow<'a, str>, bool)>) -> String {
    let mut line = String::new();
    for (index, (cell, protected)) in cells.into_iter().enumerate() {
        if index > 0 {
            line.push(',');
        }
        let cell = if protected { protect(cell) } else { cell };
        quote(&cell, &mut line);
    }
    line.push_str("\r\n");
    line
}

/// Writes `cell`, quoted when it holds a comma, a quote or a line break, with its quotes doubled.
fn quote(cell: &str, line: &mut String) {
    if !cell.contains([',', '"', '\r', '\n']) {
        line.push_str(cell);
        return;
    }
    line.push('"');
    line.push_str(&cell.replace('"', "\"\""));
    line.push('"');
}

/// `cell` with a single quote before it when a spreadsheet would read it as a formula: when it starts
/// with `=`, `+`, `-`, `@`, a tab or a carriage return. A number with a sign, such as `-5`, is kept
/// as it is, since a spreadsheet reads it as a number.
pub(crate) fn protect(cell: Cow<'_, str>) -> Cow<'_, str> {
    match cell.as_bytes().first() {
        Some(b'+' | b'-') if is_number(&cell) => cell,
        Some(b'=' | b'+' | b'-' | b'@' | b'\t' | b'\r') => Cow::Owned(format!("'{cell}")),
        _ => cell,
    }
}

/// Whether `text` is a decimal number, such as `-5`, `+4.2` or `1e3`. Rust's own parsers also take
/// `inf` and `NaN`, which a spreadsheet reads as a name, so a formula.
fn is_number(text: &str) -> bool {
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    let (mantissa, exponent) = match unsigned.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (unsigned, None),
    };
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let mantissa = match mantissa.split_once('.') {
        Some((whole, fraction)) => !(whole.is_empty() && fraction.is_empty()) && digits(whole) && digits(fraction),
        None => !mantissa.is_empty() && digits(mantissa),
    };
    let exponent = exponent.is_none_or(|exponent| {
        let exponent = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        !exponent.is_empty() && digits(exponent)
    });
    mantissa && exponent
}

#[cfg(test)]
mod tests {
    use super::*;

    fn protected(cell: &str) -> String {
        protect(Cow::Borrowed(cell)).into_owned()
    }

    #[test]
    fn a_cell_that_a_spreadsheet_would_run_starts_with_a_quote() {
        for formula in [
            "=HYPERLINK(\"https://evil.example\")",
            "+cmd",
            "-2+3",
            "@SUM(A1)",
            "\tx",
            "\rx",
            "-inf",
            "+NaN",
            "-",
        ] {
            assert_eq!(protected(formula), format!("'{formula}"), "{formula:?}");
        }
    }

    #[test]
    fn other_cells_and_signed_numbers_stay_as_they_are() {
        for cell in [
            "", "Hello", "a=b", "-5", "+42", "-4.2", "+.5", "-1e3", "-2E-7", "42", " =x",
        ] {
            assert_eq!(protected(cell), cell, "{cell:?}");
        }
    }

    #[test]
    fn a_line_quotes_what_would_split_its_cells() {
        let line = line([
            (Cow::Borrowed("plain"), true),
            (Cow::Borrowed("a, b"), true),
            (Cow::Borrowed("say \"hi\""), true),
            (Cow::Borrowed("two\nlines"), true),
            (Cow::Borrowed(""), true),
        ]);
        assert_eq!(line, "plain,\"a, b\",\"say \"\"hi\"\"\",\"two\nlines\",\r\n");
    }

    #[test]
    fn a_line_protects_only_the_cells_whose_column_has_not_opted_out() {
        let line = line([(Cow::Borrowed("=1+1"), true), (Cow::Borrowed("=1+1"), false)]);
        assert_eq!(line, "'=1+1,=1+1\r\n");
    }
}
