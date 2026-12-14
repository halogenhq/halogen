//! The conditions of a table's full-text search on a resource's model, whatever the model.

use laravel::db::{self, AssertSqlSafe, Condition, Driver, Search, raw};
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
