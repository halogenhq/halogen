use laravel::db::{self, AssertSqlSafe, Condition, Driver, Search, col, raw};
use laravel::model::Model;

use super::conditions::qualified;
use crate::model_database::{connection, quote_column};
use crate::table::Table;
use crate::table::search::{fts_table, fts5_query, mysql_full_text_query, postgres_full_text_query};

/// The condition that the text `columns` of `M` hold every one of `terms` in their full-text index:
/// [`full_text_search`] on Postgres, MySQL and MariaDB, and on SQLite, which `db::search` doesn't
/// run on (U30), the FTS5 table whose rows are the model's by key, filtered to `columns`, so that a
/// column of the index withheld from the user matches nothing. `None` when there is no column or no
/// word to look for.
///
/// # Errors
///
/// Fails when the model's connection can't be resolved, or the words can't be escaped.
pub fn full_text_match<M: Model>(
    table: &Table<M>,
    columns: &[&str],
    terms: &[String],
) -> laravel::Result<Option<Condition>> {
    if columns.is_empty() {
        return Ok(None);
    }
    let connection = connection::<M>()?;
    let driver = connection.driver();
    if driver != Driver::Sqlite {
        return Ok(full_text_search(table, columns, terms, driver).map(Into::into));
    }
    let words = fts5_query(columns, terms);
    if words.is_empty() {
        return Ok(None);
    }
    let meta = M::META;
    let fts = quote_column(driver, &fts_table(meta.table));
    let words = connection.escape(words.as_str())?;
    let key = quote_column(driver, &qualified::<M>(meta.key.name()));
    let matches = raw!(AssertSqlSafe(format!(
        "{key} in (select rowid from {fts} where {fts} match {})",
        words.as_str(),
    )));
    Ok(Some(matches.into()))
}

/// The `db::search` of `terms` in the text `columns` of `M` on Postgres, MySQL and MariaDB, in the
/// table's text search configuration on Postgres. `None` on SQLite, and when MySQL's index holds
/// none of the words.
pub fn full_text_search<M: Model>(
    table: &Table<M>,
    columns: &[&str],
    terms: &[String],
    driver: Driver,
) -> Option<Search> {
    let columns = columns.iter().map(|name| qualified::<M>(name));
    match driver {
        Driver::Postgres => {
            let search = db::search(columns, postgres_full_text_query(terms)).websearch();
            Some(match table.full_text_language() {
                Some(language) => search.language(language),
                None => search,
            })
        }
        Driver::MySql | Driver::MariaDb => {
            let words = mysql_full_text_query(terms);
            (!words.is_empty()).then(|| db::search(columns, words).boolean())
        }
        Driver::Sqlite => None,
    }
}

/// The condition that a full-text search finds a record of `M`: its index does, by `full_text`, or
/// the record meets a condition of each of `terms`, those of a term on the columns and the relations
/// that the index doesn't cover. A term without one matches nothing there, which leaves the index
/// alone.
pub fn found<M: Model>(full_text: Option<Condition>, terms: Vec<Vec<Condition>>) -> Condition {
    found_in(M::META.table, M::META.key.name(), full_text, terms)
}

fn found_in(table: &str, key: &str, full_text: Option<Condition>, terms: Vec<Vec<Condition>>) -> Condition {
    let mut branches: Vec<Condition> = full_text.into_iter().collect();
    if terms.iter().all(|term| !term.is_empty()) {
        if terms.len() == 1 {
            branches.extend(terms.into_iter().flatten());
        } else if !terms.is_empty() {
            branches.push(db::all(terms.into_iter().map(|term| any_by_key(table, key, term))));
        }
    }
    any_by_key(table, key, branches)
}

const FOUND: &str = "halogen_found";
const FOUND_KEY: &str = "halogen_found_key";

// No engine reads a full-text index and another one for the two sides of an `or`, where each
// condition alone reads its own. The union is a table of the subquery rather than the subquery
// itself, since MySQL joins the keys of a single `select` alone.
fn any_by_key(table: &str, key: &str, mut conditions: Vec<Condition>) -> Condition {
    if conditions.len() < 2 {
        return conditions.pop().unwrap_or_else(|| db::any(conditions));
    }
    let key = format!("{table}.{key}");
    let branches = conditions
        .into_iter()
        .map(|condition| db::table(table).select([col(&key).alias(FOUND_KEY)]).filter(condition));
    let keys = db::table(db::sub(db::union(branches), FOUND)).select([format!("{FOUND}.{FOUND_KEY}")]);
    col(&key).is_in(keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by_text() -> Condition {
        col("posts.title").contains("linh")
    }

    fn by_author() -> Condition {
        col("posts.user_id").is_in([4_i64])
    }

    fn by_key() -> Condition {
        col("posts.id").eq(4_i64)
    }

    fn keys_of(conditions: impl IntoIterator<Item = Condition>) -> Condition {
        let branches = conditions.into_iter().map(|condition| {
            db::table("posts")
                .select([col("posts.id").alias("halogen_found_key")])
                .filter(condition)
        });
        col("posts.id")
            .is_in(db::table(db::sub(db::union(branches), "halogen_found")).select(["halogen_found.halogen_found_key"]))
    }

    fn same(condition: &Condition, expected: &Condition) {
        assert_eq!(format!("{condition:?}"), format!("{expected:?}"));
    }

    #[test]
    fn a_search_that_the_index_alone_answers_reads_it_directly() {
        same(&found_in("posts", "id", Some(by_text()), Vec::new()), &by_text());
        let unmatched = vec![vec![by_author()], Vec::new()];
        same(&found_in("posts", "id", Some(by_text()), unmatched), &by_text());
    }

    #[test]
    fn a_term_found_elsewhere_adds_the_keys_of_each_of_its_conditions() {
        let found = found_in("posts", "id", Some(by_text()), vec![vec![by_author(), by_key()]]);
        same(&found, &keys_of([by_text(), by_author(), by_key()]));
    }

    #[test]
    fn several_terms_found_elsewhere_are_all_met_by_one_record() {
        let terms = vec![vec![by_author(), by_key()], vec![by_author()]];
        let both = keys_of([by_author(), by_key()]) & by_author();
        same(
            &found_in("posts", "id", Some(by_text()), terms),
            &keys_of([by_text(), both]),
        );
    }

    #[test]
    fn a_search_that_nothing_matches_finds_nothing() {
        same(
            &found_in("posts", "id", None, vec![Vec::new()]),
            &db::any(Vec::<Condition>::new()),
        );
    }
}
