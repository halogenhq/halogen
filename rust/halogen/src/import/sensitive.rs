use super::{Importer, Row};
use crate::list_cell::split_list;

const MARK: &str = "•••";

// `reason`, why `row` failed, without what the cells of its sensitive columns hold. Any message may quote one, a host's
// own included, so this reads the words and not their source.
pub(super) fn conceal(reason: String, importer: &Importer, row: &Row<'_>) -> String {
    let mut texts = Vec::new();
    for (name, index) in row.mapping {
        let Some((column, _)) = importer.column_of(name).filter(|(column, _)| column.is_sensitive) else {
            continue;
        };
        let cell = row.cells.get(*index).map_or("", String::as_str).trim();
        let cast = column.text(cell, row.options);
        let cast = cast.as_str().unwrap_or_default();
        let items = if column.is_list {
            split_list(cast, column.separator)
        } else {
            Vec::new()
        };
        for text in [cell, cast].into_iter().chain(items.iter().map(String::as_str)) {
            texts.extend(row.reads.spellings(name, text.trim()));
        }
    }
    texts.retain(|text| !text.is_empty());
    // A text may hold a shorter one.
    texts.sort_by_key(|text| std::cmp::Reverse(text.len()));
    texts.iter().fold(reason, |reason, text| without(&reason, text))
}

// The 1 of 10 is no quote of a cell that holds 1.
fn without(reason: &str, text: &str) -> String {
    let is_word = |at: Option<usize>| {
        at.and_then(|at| reason.as_bytes().get(at))
            .is_some_and(u8::is_ascii_alphanumeric)
    };
    let mut concealed = String::with_capacity(reason.len());
    let mut kept = 0;
    for (start, _) in reason.match_indices(text) {
        let end = start + text.len();
        if !is_word(start.checked_sub(1)) && !is_word(Some(end)) {
            concealed.push_str(&reason[kept..start]);
            concealed.push_str(MARK);
            kept = end;
        }
    }
    concealed.push_str(&reason[kept..]);
    concealed
}
