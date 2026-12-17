use laravel::db::{
    self, AfterCommitError, AssertSqlSafe, Condition, Connection, DatabaseError, Driver, Expr, Value, col, raw,
};
use laravel::model::Model;

use crate::macro_support::pinned;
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

/// The table of the tokens that the users' steps spent, beside the conversations' messages: their
/// table's name with `_tokens` in place of `_messages`, as `halogen_conversation_tokens`.
pub fn tokens_table(messages: &str) -> String {
    format!("{}_tokens", messages.strip_suffix("_messages").unwrap_or(messages))
}

/// `column`, as a query names it, quoted for `driver`.
pub fn quote_column(driver: Driver, column: &str) -> String {
    let mark = match driver {
        Driver::MySql | Driver::MariaDb => '`',
        Driver::Postgres | Driver::Sqlite => '"',
    };
    quote_identifier(column, mark)
}

// The condition that the text `column`, as a query on `connection` names it, contains `term`: ignoring case and accents
// when `folded`, so that "pho" finds "Phở", or else the exact text (D41). Each driver gets there its own way, and a `%`,
// `_` or `\` of the term matches only itself. In `Trigram` mode, Postgres folds accents through `immutable_unaccent`,
// which a trigram index of the column can hold.
pub(crate) fn text_matches(
    connection: &Connection,
    column: &str,
    term: &str,
    folded: bool,
    mode: SearchMode,
) -> laravel::Result<Condition> {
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

/// Whether a write failed with `error` because another transaction took its unique key since this one read it.
pub fn lost_race(error: &laravel::Error) -> bool {
    // MariaDB refuses a key newer than the transaction's snapshot with its error 1020, not as a duplicate.
    db::is_unique_violation(error)
        || error
            .downcast_ref::<DatabaseError>()
            .and_then(DatabaseError::as_server_error)
            .is_some_and(|server| server.mysql_errno == Some(1020))
}

/// Runs `write` in a transaction on `M`'s connection when `enabled`, so that the queries of the
/// model's hooks and of the resource's hooks join it, and an error rolls all of them back.
pub async fn transaction<M: Model, T>(
    enabled: bool,
    write: impl AsyncFnOnce() -> laravel::Result<T>,
) -> laravel::Result<T> {
    let write = pinned(|| write());
    if !enabled {
        return write.await;
    }
    transaction_on(&connection::<M>()?, write).await
}

/// What `write` answers once its transaction on `connection` commits. A listener or other work that waited for the
/// commit and failed is reported, since the write is saved.
pub(crate) async fn transaction_on<T>(
    connection: &Connection,
    write: impl Future<Output = laravel::Result<T>>,
) -> laravel::Result<T> {
    let mut written = None;
    let answer = &mut written;
    let ended = connection
        .transaction(async move |_| {
            *answer = Some(write.await?);
            Ok(())
        })
        .await;
    match (written, ended) {
        (Some(written), Ok(())) => Ok(written),
        (Some(written), Err(error)) if error.is::<AfterCommitError>() => {
            laravel::report(error);
            Ok(written)
        }
        (_, Err(error)) => Err(error),
        (None, Ok(())) => unreachable!("a transaction commits what its write answered"),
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
