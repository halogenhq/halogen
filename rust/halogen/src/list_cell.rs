//! A list in one cell of a file, as an export writes it and an import reads it.
//! `conformance/vectors/list-cells.json` has the cases.

use serde_json::Value;

/// Whether `items` are lists themselves, such as a key-value field's pairs in order, which a cell holds as JSON.
pub(crate) fn is_nested(items: &[Value]) -> bool {
    items.iter().any(Value::is_array)
}

/// `items` between separators, each that the separator would split in quotes.
pub(crate) fn join(items: impl IntoIterator<Item = String>, separator: &str) -> String {
    // An import trims its items, so a comma alone splits one too where the separator is a comma and a space.
    let mark = match separator.trim() {
        "" => separator,
        mark => mark,
    };
    let items: Vec<String> = items
        .into_iter()
        .map(|item| {
            if item.starts_with('"') || (!mark.is_empty() && item.contains(mark)) {
                format!("\"{}\"", item.replace('"', "\"\""))
            } else {
                item
            }
        })
        .collect();
    items.join(separator)
}

/// The items of `cell`, which stand between separators, without the blank ones. An item that holds the
/// separator goes in quotes, as an export writes it. An empty `separator` is a comma. A
/// [`RelatedValue`](crate::form::RelatedValue) of a list reads its cell with it.
pub fn split_list(cell: &str, separator: &str) -> Vec<String> {
    let separator = if separator.is_empty() { "," } else { separator };
    let mut items = Vec::new();
    let mut rest = cell.trim();
    while !rest.is_empty() {
        let (item, after) = quoted(rest, separator).unwrap_or_else(|| {
            let (item, after) = rest.split_once(separator).unwrap_or((rest, ""));
            (item.to_owned(), after)
        });
        let item = item.trim();
        if !item.is_empty() {
            items.push(item.to_owned());
        }
        rest = after.trim_start();
    }
    items
}

// The item in quotes that `text` starts with, and what follows its separator.
fn quoted<'t>(text: &'t str, separator: &str) -> Option<(String, &'t str)> {
    let mut rest = text.strip_prefix('"')?;
    let mut item = String::new();
    loop {
        let (before, after) = rest.split_once('"')?;
        item.push_str(before);
        let Some(escaped) = after.strip_prefix('"') else {
            rest = after;
            break;
        };
        item.push('"');
        rest = escaped;
    }
    let after = rest
        .strip_prefix(separator)
        .or_else(|| rest.trim_start().strip_prefix(separator));
    match after {
        Some(after) => Some((item, after)),
        None => rest.trim().is_empty().then_some((item, "")),
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[derive(Deserialize)]
    struct Case {
        cell: String,
        separator: String,
        items: Vec<String>,
    }

    #[derive(Deserialize)]
    struct Cases {
        written: Vec<Case>,
        read: Vec<Case>,
    }

    #[test]
    fn a_list_is_one_cell_in_every_language() {
        let cases = include_str!("../../../conformance/vectors/list-cells.json");
        let cases: Cases = serde_json::from_str(cases).unwrap();
        assert!(!cases.written.is_empty() && !cases.read.is_empty());
        for case in &cases.written {
            assert_eq!(join(case.items.clone(), &case.separator), case.cell);
        }
        for case in cases.written.iter().chain(&cases.read) {
            assert_eq!(split_list(&case.cell, &case.separator), case.items, "{}", case.cell);
        }
    }
}
