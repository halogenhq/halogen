use std::fmt::Write as _;

use ammonia::url::Url;
use laravel::config::database::Source;
use laravel::db::{
    self, AfterCommitError, AssertSqlSafe, Condition, Connection, DatabaseError, Driver, Expr, Value, Values, col, raw,
};
use laravel::model::Model;

use crate::macro_support::pinned;
use crate::table::SearchMode;
use crate::table::search::{Place, quote_identifier, text_pattern};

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
    connection_of(M::META.connection)
}

/// The connection named `name`, as a model names its own, or the default one.
pub(crate) fn connection_of(name: Option<&str>) -> laravel::Result<Connection> {
    match name {
        Some(name) => db::connection(name),
        None => db::default_connection(),
    }
}

/// Whether the records of `related` are out of reach of a query on the connection of `own`: they name a connection to
/// another database. Records that name none are read on the connection of the ones that relate them.
pub(crate) fn is_out_of_reach(own: Option<&str>, related: Option<&str>, table: &str) -> bool {
    let Some(related) = related else {
        return false;
    };
    match (connection_of(own), connection_of(Some(related))) {
        (Ok(own), Ok(related)) => own.name() != related.name() && are_apart(&own, &related, table),
        _ => false,
    }
}

// Two connections may read one database, each as a user of its own. Only what the URLs tell apart is another one, and a
// table that names its database, as `stock.products`, needs the same server alone.
fn are_apart(own: &Connection, related: &Connection, table: &str) -> bool {
    let (Source::Url(own_url), Source::Url(related_url)) =
        (&own.configuration().source, &related.configuration().source)
    else {
        return false;
    };
    let (Ok(own_url), Ok(related_url)) = (Url::parse(own_url), Url::parse(related_url)) else {
        return false;
    };
    let ports = own_url.port().zip(related_url.port());
    own.driver() != related.driver()
        || own_url.host() != related_url.host()
        || ports.is_some_and(|(own, related)| own != related)
        || (own_url.path() != related_url.path() && !table.contains('.'))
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

/// Whether `connection` is one of PostgreSQL that can't call `unaccent`, since its database has no such
/// extension, or has it in a schema outside the connection's search path.
pub(crate) async fn lacks_unaccent(connection: &Connection) -> laravel::Result<bool> {
    if connection.driver() != Driver::Postgres {
        return Ok(false);
    }
    let found = connection
        .query("select to_regprocedure('unaccent(text)')::text")
        .select()
        .await?;
    match found.first() {
        Some(row) => Ok(row.try_get::<Option<String>>(0)?.is_none()),
        None => Ok(true),
    }
}

// The condition that `text`, a column or a translation, holds `term` at `place`: ignoring case and accents when
// `folded`, so that "pho" finds "Phở", or else the exact text (D41). Each driver gets there its own way, and a `%`, `_`
// or `\` of the term matches only itself. In `Trigram` mode, Postgres folds accents through `immutable_unaccent`, which
// a trigram index of the column can hold.
pub(crate) fn text_matches(
    driver: Driver,
    text: Expr,
    term: &str,
    folded: bool,
    mode: SearchMode,
    place: Place,
) -> Condition {
    let pattern = text_pattern(term, place);
    match (driver, folded) {
        (Driver::Postgres, true) if mode == SearchMode::Trigram => {
            Expr::from(raw!("immutable_unaccent({text})")).like(raw!("immutable_unaccent({pattern})"))
        }
        (Driver::Postgres, true) => Expr::from(raw!("unaccent({text})")).like(raw!("unaccent({pattern})")),
        // MySQL and MariaDB refuse a collation of utf8mb4 on a column of another character set, such as latin1.
        (Driver::MySql, true) => {
            Expr::from(raw!("convert({text} using utf8mb4) collate utf8mb4_0900_ai_ci")).like(pattern)
        }
        (Driver::MariaDb, true) => {
            Expr::from(raw!("convert({text} using utf8mb4) collate utf8mb4_uca1400_ai_ci")).like(pattern)
        }
        // SQLite's `like` folds the case of ASCII letters only, until it folds Unicode (U23).
        (Driver::Sqlite, true) => match place {
            Place::Within => text.contains(term),
            Place::AtStart => text.starts_with(term),
            Place::Entirely => raw!("cast({text} as text) = {term} collate nocase").into(),
        },
        // SQLite's case-sensitive `like` is a `glob`, whose pattern can't hold a literal `%` or `_`.
        (Driver::Sqlite, false) => match place {
            Place::Within => raw!("instr({text}, {term}) > 0"),
            Place::AtStart => raw!("instr({text}, {term}) = 1"),
            Place::Entirely => raw!("cast({text} as text) = {term} collate binary"),
        }
        .into(),
        (Driver::Postgres | Driver::MySql | Driver::MariaDb, false) => text.like_case_sensitive(pattern),
    }
}

/// `column` at each record's own position, by its key, for a mass update of those records.
///
/// # Errors
///
/// Fails when `M`'s connection isn't configured.
pub fn positions<M: Model>(
    column: &str,
    positions: &[(serde_json::Value, serde_json::Value)],
) -> laravel::Result<Values> {
    let connection = connection::<M>()?;
    // Literals, since two more binds for each record would pass an engine's limit on a list that `max_selectable_records`
    // allows: SQLite's is 32,766.
    let mut cases = format!("case {}", quote_column(connection.driver(), M::META.key.name()));
    for (key, position) in positions {
        let key = match key {
            serde_json::Value::String(key) => connection.escape(key.as_str())?.as_str().to_owned(),
            // A number's text is its literal.
            key => key.to_string(),
        };
        write!(cases, " when {key} then {position}")?;
    }
    Ok(Values::new().set(column, raw!(AssertSqlSafe(format!("{cases} end")))))
}

// The condition that `column`, which holds text or JSON, has `word` anywhere, whatever its case.
pub(crate) fn mentions(driver: Driver, column: &str, word: &str) -> Condition {
    let column = col(column);
    let text = match driver {
        Driver::MySql | Driver::MariaDb => raw!("cast({column} as char)"),
        Driver::Postgres | Driver::Sqlite => raw!("cast({column} as text)"),
    };
    Expr::from(text).contains(word)
}

/// The condition that `M`'s JSON column `passkeys` holds the passkey whose credential ID is `id`, in
/// unpadded base64url, as `#[derive(HasPasskeys)]` finds a passkey's user: the containment of
/// PostgreSQL and MySQL, and on SQLite, whose `json_contains` checks no object, each passkey's ID.
///
/// # Errors
///
/// Fails when `M`'s connection isn't configured.
#[cfg(feature = "passkeys")]
pub fn holds_passkey<M: Model>(id: &str) -> laravel::Result<Condition> {
    let connection = connection::<M>()?;
    let column = format!("{}.passkeys", M::META.table);
    Ok(match connection.driver() {
        Driver::Sqlite => {
            let column = col(column);
            raw!(
                "exists (select 1 from json_each({column}) where json_extract(\"json_each\".\"value\", \
                 '$.credential.cred.cred_id') = {id})"
            )
            .into()
        }
        Driver::Postgres | Driver::MySql | Driver::MariaDb => {
            col(column).json_contains(serde_json::json!([{ "credential": { "cred": { "cred_id": id } } }]))
        }
    })
}

// The text that the JSON column `column`, as a query names it, holds under `locale`, one of the panel's content locales:
// NULL for a missing key or a `null`.
pub(crate) fn translation(column: &str, locale: &str) -> Expr {
    col(format!("{column}->{locale}"))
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

/// Whether a write failed with `error` because a text is past its column's length or a number past its range.
pub(crate) fn is_too_long(error: &laravel::Error) -> bool {
    error
        .downcast_ref::<DatabaseError>()
        .and_then(DatabaseError::as_server_error)
        .is_some_and(|server| matches!(server.code.as_deref(), Some("22001" | "22003")))
}

/// Whether a delete failed with `error` because rows of another table still refer to the row.
pub(crate) fn is_referenced(error: &laravel::Error) -> bool {
    // The framework classifies no constraint that restricts at once: PostgreSQL 18 reports one with a code of its own,
    // and SQLite as a trigger's.
    db::is_foreign_key_violation(error)
        || error
            .downcast_ref::<DatabaseError>()
            .and_then(DatabaseError::as_server_error)
            .is_some_and(|server| match server.code.as_deref() {
                Some("23001") => true,
                Some("1811") => server.message.contains("FOREIGN KEY"),
                _ => false,
            })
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
