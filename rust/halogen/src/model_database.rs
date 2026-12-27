use std::fmt::Write as _;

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

// The condition that the text `column`, as a query on `connection` names it, holds `term` at `place`: ignoring case and
// accents when `folded`, so that "pho" finds "Phở", or else the exact text (D41). Each driver gets there its own way,
// and a `%`, `_` or `\` of the term matches only itself. In `Trigram` mode, Postgres folds accents through
// `immutable_unaccent`, which a trigram index of the column can hold.
pub(crate) fn text_matches(
    connection: &Connection,
    column: &str,
    term: &str,
    folded: bool,
    mode: SearchMode,
    place: Place,
) -> laravel::Result<Condition> {
    let text = SearchedText {
        sql: quote_column(connection.driver(), column),
        expr: col(column),
    };
    text.matches(connection, term, folded, mode, place)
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
    let text = match driver {
        Driver::MySql | Driver::MariaDb => "char",
        Driver::Postgres | Driver::Sqlite => "text",
    };
    let column = quote_column(driver, column);
    Expr::from(raw!(AssertSqlSafe(format!("cast({column} as {text})")))).contains(word)
}

// The condition that the JSON column `column` holds text under `locale` that contains `term`, as `text_matches` matches a
// column's.
pub(crate) fn translation_matches(
    connection: &Connection,
    column: &str,
    locale: &str,
    term: &str,
    folded: bool,
) -> laravel::Result<Condition> {
    let sql = json_text(connection.driver(), column, locale);
    let text = SearchedText {
        expr: Expr::from(raw!(AssertSqlSafe(sql.clone()))),
        sql,
    };
    text.matches(connection, term, folded, SearchMode::Contains, Place::Within)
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
            let column = quote_column(Driver::Sqlite, &column);
            let id = connection.escape(id)?;
            raw!(AssertSqlSafe(format!(
                "exists (select 1 from json_each({column}) where json_extract(\"json_each\".\"value\", \
                 '$.credential.cred.cred_id') = {})",
                id.as_str()
            )))
            .into()
        }
        Driver::Postgres | Driver::MySql | Driver::MariaDb => {
            col(column).json_contains(serde_json::json!([{ "credential": { "cred": { "cred_id": id } } }]))
        }
    })
}

// The condition that the JSON column `column` holds no text under `locale`: no such key, `null`, or blank text.
pub(crate) fn untranslated(driver: Driver, column: &str, locale: &str) -> Condition {
    let text = json_text(driver, column, locale);
    raw!(AssertSqlSafe(format!("coalesce(trim({text}), '') = ''"))).into()
}

/// The text that the JSON column `column`, as a query names it, holds under `locale`, worded for
/// `driver` as its manual words a member's text: `->>` on PostgreSQL, `json_extract` on SQLite, and
/// `json_unquote(json_extract(..))` on MySQL and MariaDB, where a JSON `null` would read as the
/// text `null` without the `json_type` check. A missing key or a `null` is NULL. `locale` is one of
/// the panel's content locales, a BCP 47 tag of letters, digits and dashes, which the boot checked.
pub(crate) fn json_text(driver: Driver, column: &str, locale: &str) -> String {
    debug_assert!(
        locale.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
        "`{locale}` is a content locale"
    );
    let quoted = quote_column(driver, column);
    match driver {
        Driver::Postgres => format!("({quoted} ->> '{locale}')"),
        Driver::MySql | Driver::MariaDb => {
            let value = format!("json_extract({quoted}, '$.\"{locale}\"')");
            format!("(case when json_type({value}) <> 'NULL' then json_unquote({value}) end)")
        }
        Driver::Sqlite => format!("json_extract({quoted}, '$.\"{locale}\"')"),
    }
}

// Text that a search matches: as SQL, for the conditions that each driver words itself, and as the query builder's
// expression, for those that it words.
struct SearchedText {
    sql: String,
    expr: Expr,
}

impl SearchedText {
    fn matches(
        self,
        connection: &Connection,
        term: &str,
        folded: bool,
        mode: SearchMode,
        place: Place,
    ) -> laravel::Result<Condition> {
        let Self { sql, expr } = self;
        let collated = |collation: &str| Expr::from(raw!(AssertSqlSafe(format!("{sql} collate {collation}"))));
        let pattern = text_pattern(term, place);
        Ok(match (connection.driver(), folded) {
            (Driver::Postgres, true) if mode == SearchMode::Trigram => {
                Expr::from(raw!(AssertSqlSafe(format!("immutable_unaccent({sql})"))))
                    .like(raw!("immutable_unaccent({pattern})"))
            }
            (Driver::Postgres, true) => {
                Expr::from(raw!(AssertSqlSafe(format!("unaccent({sql})")))).like(raw!("unaccent({pattern})"))
            }
            (Driver::MySql, true) => collated("utf8mb4_0900_ai_ci").like(pattern),
            (Driver::MariaDb, true) => collated("utf8mb4_uca1400_ai_ci").like(pattern),
            // SQLite's `like` folds the case of ASCII letters only, until it folds Unicode (U23).
            (Driver::Sqlite, true) => match place {
                Place::Within => expr.contains(term),
                Place::AtStart => expr.starts_with(term),
                Place::Entirely => {
                    let term = connection.escape(term)?;
                    raw!(AssertSqlSafe(format!(
                        "cast({sql} as text) = {} collate nocase",
                        term.as_str()
                    )))
                    .into()
                }
            },
            // SQLite's case-sensitive `like` is a `glob`, whose pattern can't hold a literal `%` or `_`,
            // so the term is a literal there, which the connection escapes.
            (Driver::Sqlite, false) => {
                let term = connection.escape(term)?;
                let term = term.as_str();
                raw!(AssertSqlSafe(match place {
                    Place::Within => format!("instr({sql}, {term}) > 0"),
                    Place::AtStart => format!("instr({sql}, {term}) = 1"),
                    Place::Entirely => format!("cast({sql} as text) = {term} collate binary"),
                }))
                .into()
            }
            (Driver::Postgres | Driver::MySql | Driver::MariaDb, false) => expr.like_case_sensitive(pattern),
        })
    }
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
    fn each_engine_reads_a_locales_text_out_of_a_json_column_as_its_manual_words_it() {
        for (driver, text) in [
            (Driver::Postgres, r#"("products"."summary" ->> 'pt-BR')"#),
            (
                Driver::MySql,
                "(case when json_type(json_extract(`products`.`summary`, '$.\"pt-BR\"')) <> 'NULL' then \
                 json_unquote(json_extract(`products`.`summary`, '$.\"pt-BR\"')) end)",
            ),
            (Driver::Sqlite, r#"json_extract("products"."summary", '$."pt-BR"')"#),
        ] {
            assert_eq!(json_text(driver, "products.summary", "pt-BR"), text, "{driver:?}");
        }
    }

    #[test]
    fn a_value_is_null_whatever_its_type() {
        assert!(is_null(&Value::Text(None)));
        assert!(is_null(&Value::BigInteger(None)));
        assert!(!is_null(&Value::BigInteger(Some(0))));
        assert!(!is_null(&Value::Text(Some("".into()))));
    }
}
