//! What a table's search sends the database (D41).
//!
//! A search ignores case and accents by default, so that "pho" and "PHỞ" both find "Phở", and a
//! `without_search_folding()` column matches the exact text. `halogen` builds without a database
//! driver, so `#[halogen::resource]` compiles each match for the driver of the model's connection:
//!
//! | Engine | Folded | Exact |
//! |---|---|---|
//! | Postgres | `unaccent(column) ilike unaccent(pattern)`, with the `unaccent` extension | `column like pattern` |
//! | MySQL | `column collate utf8mb4_0900_ai_ci like pattern` | `column like pattern collate utf8mb4_bin` |
//! | MariaDB | `column collate utf8mb4_uca1400_ai_ci like pattern` | `column like pattern collate utf8mb4_bin` |
//! | SQLite | `column like pattern`, which folds the case of ASCII letters only (U23) | `instr(column, term) > 0` |
//!
//! The pattern is [`contains_pattern`]'s, bound as a parameter, and the column is
//! [`quote_identifier`]'s. SQLite's exact match names the
//! term as a literal, which laravel-rust escapes: its case-sensitive `like` becomes a `glob`, whose
//! pattern can't hold a literal `%` or `_`.

/// The `like` pattern that matches the text containing `term`, with `\` escaping the `%`, `_` and
/// `\` of the term, which then match only themselves. Postgres, MySQL and MariaDB escape with `\`
/// unless told otherwise.
pub fn contains_pattern(term: &str) -> String {
    let mut pattern = String::with_capacity(term.len() + 2);
    pattern.push('%');
    for character in term.chars() {
        if matches!(character, '\\' | '%' | '_') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

/// `column`, as `name` or `table.name`, quoted as SQL identifiers with `mark`: the backtick of MySQL
/// and MariaDB, or the double quote of Postgres and SQLite, for the SQL that the query builder can't
/// write, such as a collation. A mark inside a name is doubled.
pub fn quote_identifier(column: &str, mark: char) -> String {
    let mut quoted = String::with_capacity(column.len() + 4);
    for (index, part) in column.split('.').enumerate() {
        if index > 0 {
            quoted.push('.');
        }
        quoted.push(mark);
        for character in part.chars() {
            if character == mark {
                quoted.push(mark);
            }
            quoted.push(character);
        }
        quoted.push(mark);
    }
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identifier_is_quoted_part_by_part() {
        assert_eq!(quote_identifier("posts.title", '"'), r#""posts"."title""#);
        assert_eq!(quote_identifier("title", '`'), "`title`");
        assert_eq!(quote_identifier(r#"odd"name"#, '"'), r#""odd""name""#);
    }

    #[test]
    fn a_pattern_contains_the_term_with_its_wildcards_escaped() {
        assert_eq!(contains_pattern("phở"), "%phở%");
        assert_eq!(contains_pattern("100%_off"), r"%100\%\_off%");
        assert_eq!(contains_pattern(r"C:\docs"), r"%C:\\docs%");
        assert_eq!(contains_pattern(""), "%%");
    }
}
