//! What every resource's writes run on its model's database: the model's connection, the
//! transaction of a write and the settling of the files that it stored.

use laravel::db::{self, AssertSqlSafe, Condition, Connection, Driver, Expr, Value, Values, col, raw};
use laravel::model::Model;

use crate::form::StoredFiles;
use crate::model_column::table_rows;
use crate::table::SearchMode;
use crate::table::search::{contains_pattern, quote_identifier};

/// Whether `value` is a NULL of its type.
pub fn is_null(value: &Value<'_>) -> bool {
    matches!(
        value,
        Value::Boolean(None)
            | Value::SmallInteger(None)
            | Value::Integer(None)
            | Value::BigInteger(None)
            | Value::UnsignedInteger(None)
            | Value::Real(None)
            | Value::Double(None)
            | Value::Text(None)
            | Value::Binary(None)
            | Value::Date(None)
            | Value::Time(None)
            | Value::DateTime(None)
            | Value::Timestamp(None)
            | Value::Decimal(None)
            | Value::Json(None)
            | Value::Uuid(None)
            | Value::Ulid(None)
            | Value::Vector(None)
    )
}

/// `M`'s connection, whose driver decides the SQL that differs between engines.
pub fn connection<M: Model>() -> laravel::Result<Connection> {
    match M::META.connection {
        Some(name) => db::connection(name),
        None => db::default_connection(),
    }
}

/// `column`, as a query names it, quoted for `driver`.
pub fn quote_column(driver: Driver, column: &str) -> String {
    let mark = match driver {
        Driver::MySql | Driver::MariaDb => '`',
        Driver::Postgres | Driver::Sqlite => '"',
    };
    quote_identifier(column, mark)
}

/// The condition that the text `column` of `M`, as a query names it, contains `term`: ignoring
/// case and accents when `folded`, so that "pho" finds "Phở", or else the exact text (D41). Each
/// driver gets there its own way, and a `%`, `_` or `\` of the term matches only itself. In
/// `Trigram` mode, Postgres folds accents through `immutable_unaccent`, which a trigram index of
/// the column can hold.
pub fn text_matches<M: Model>(column: &str, term: &str, folded: bool, mode: SearchMode) -> laravel::Result<Condition> {
    let connection = connection::<M>()?;
    let driver = connection.driver();
    let quoted = quote_column(driver, column);
    let collated = |collation: &str| Expr::from(raw!(AssertSqlSafe(format!("{quoted} collate {collation}"))));
    let pattern = contains_pattern(term);
    Ok(match (driver, folded) {
        (Driver::Postgres, true) if mode == SearchMode::Trigram => {
            Expr::from(raw!(AssertSqlSafe(format!("immutable_unaccent({quoted})"))))
                .like(raw!("immutable_unaccent({pattern})"))
        }
        (Driver::Postgres, true) => {
            Expr::from(raw!(AssertSqlSafe(format!("unaccent({quoted})")))).like(raw!("unaccent({pattern})"))
        }
        (Driver::MySql, true) => collated("utf8mb4_0900_ai_ci").like(pattern),
        (Driver::MariaDb, true) => collated("utf8mb4_uca1400_ai_ci").like(pattern),
        // SQLite's `like` folds the case of ASCII letters only, until it folds Unicode (U23).
        (Driver::Sqlite, true) => col(column).contains(term),
        // SQLite's case-sensitive `like` is a `glob`, whose pattern can't hold a literal `%` or `_`,
        // so the term is a literal there, which the connection escapes.
        (Driver::Sqlite, false) => {
            let term = connection.escape(term)?;
            raw!(AssertSqlSafe(format!("instr({quoted}, {}) > 0", term.as_str()))).into()
        }
        (Driver::Postgres | Driver::MySql | Driver::MariaDb, false) => col(column).like_case_sensitive(pattern),
    })
}

/// Runs `write` in a transaction on `M`'s connection when `enabled`, so that the queries of the
/// model's hooks and of the resource's hooks join it, and an error rolls all of them back.
///
/// SQLite drops `FOR UPDATE`, which the version check and the actions' checks lock their record
/// with, and a transaction that has read can't write once another has written since: SQLite
/// refuses it as busy. On SQLite, the transaction first takes the write lock with a write that
/// changes no row, waiting for the other writers, as `BEGIN IMMEDIATE` would (U24), so that a
/// check and its write see the same row.
///
/// The write is boxed, so that the transaction's own futures hold it by pointer: on the `sync`
/// queue an import's whole run nests inside the request that starts it.
pub async fn transaction<M: Model, T>(
    enabled: bool,
    write: impl AsyncFnOnce() -> laravel::Result<T>,
) -> laravel::Result<T> {
    let write = Box::pin(write());
    if !enabled {
        return write.await;
    }
    let connection = connection::<M>()?;
    let sqlite = connection.driver() == Driver::Sqlite;
    connection
        .transaction(async move |_| {
            if sqlite {
                let key = M::META.key.name();
                table_rows::<M>()
                    .filter(raw!("1 = 0"))
                    .update(Values::new().set(key, col(key)))
                    .await?;
            }
            write.await
        })
        .await
}

/// Settles the files that a save stored: once its transaction commits, when it `saved`, deletes
/// the uploads and the files the record no longer holds, or else deletes the files it stored.
pub async fn settle(files: StoredFiles, saved: bool) -> laravel::Result<()> {
    if saved {
        db::after_commit(move || files.commit()).await
    } else {
        files.discard().await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_null_whatever_its_type() {
        assert!(is_null(&Value::Text(None)));
        assert!(is_null(&Value::BigInteger(None)));
        assert!(!is_null(&Value::BigInteger(Some(0))));
        assert!(!is_null(&Value::Text(Some("".into()))));
    }
}
