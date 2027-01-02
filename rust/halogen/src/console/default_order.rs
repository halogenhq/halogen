//! Whether an index holds the default order of a resource's list, which `halogen:doctor` checks: the
//! columns that every query of the list compares with one value, then the order's terms in their
//! directions, then the key, as each engine reads them from an index.

use laravel::db::{Connection, Direction, Driver};

use crate::model_database::quote_column;
use crate::resource::TableQuery;
use crate::resource::engine::model::ModelFacts;
use crate::resource::engine::order::{collated_name, nulls_key};
use crate::table::{Constraint, SortTarget, TableSpec};

/// The default order of a list, and the indexes of its table that may hold it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultOrder {
    driver: Driver,
    key: &'static str,
    /// The columns that the default tab and the filters' defaults compare with a value.
    equal: Vec<&'static str>,
    /// The columns that the list keeps to NULL, such as that of a soft delete.
    null: Vec<&'static str>,
    /// The order, with the key last.
    terms: Vec<Part>,
    indexes: Vec<Index>,
}

/// A term of an order, or a part of an index.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Part {
    /// A column or an expression, as [`comparable`] writes it.
    sql: String,
    descending: bool,
    nulls_first: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Index {
    unique: bool,
    /// The condition on the rows that a partial index holds.
    predicate: Option<String>,
    parts: Vec<Part>,
}

/// The default order of `table`, the list of `model`'s records, with the indexes that its database
/// has. `None` without a default sort, or for one that no
/// index can hold: by a relationship's column, a count, a group's labels or a closure.
///
/// # Errors
///
/// Fails when the database's catalog can't be read.
pub async fn default_order(
    connection: &Connection,
    table: &TableSpec,
    model: &ModelFacts,
) -> laravel::Result<Option<DefaultOrder>> {
    let driver = connection.driver();
    let query = TableQuery::parse("").apply_defaults(&table.to_schema(), "");
    let (is_nullable, is_text) = (|name: &str| model.is_nullable(name), |name: &str| model.is_text(name));
    let Some(terms) = terms(table, &query, driver, model.record().key, is_nullable, is_text) else {
        return Ok(None);
    };
    if !terms.iter().all(|(column, _)| model.has_column(column)) {
        return Ok(None);
    }
    let (mut equal, mut null) = (Vec::new(), Vec::new());
    null.extend(model.deleted_at);
    for constraint in table.constraints(query.tab.as_deref(), &query.filters) {
        match constraint {
            Constraint::Equals(column, _) => equal.push(column),
            Constraint::IsNull(column) => null.push(column),
            Constraint::Trashed(_) => null.clear(),
            _ => {}
        }
    }
    Ok(Some(DefaultOrder {
        driver,
        key: model.record().key,
        equal,
        null,
        terms: terms.into_iter().map(|(_, part)| part).collect(),
        indexes: indexes(connection, model.table).await?,
    }))
}

/// The terms of `table`'s order for `query`, as a list emits them, each with its column, and the key
/// last in the direction of the term before it.
fn terms(
    table: &TableSpec,
    query: &TableQuery,
    driver: Driver,
    key: &'static str,
    is_nullable: impl Fn(&str) -> bool,
    is_text: impl Fn(&str) -> bool,
) -> Option<Vec<(&'static str, Part)>> {
    let mut levels: Vec<(&'static str, String, bool)> = Vec::new();
    if let Some(group) = table.group_order(query) {
        if group.relation.is_some() || !group.labels.is_empty() {
            return None;
        }
        levels.push((group.column, group.column.to_owned(), group.descending));
    }
    for level in &query.sort {
        let Some(SortTarget::Columns(columns)) = table.sort_target(&level.name) else {
            return None;
        };
        levels.extend(
            columns
                .into_iter()
                .map(|column| (column, level.name.clone(), level.descending)),
        );
    }
    let is_cursor = table.pagination_mode().is_cursor();
    let mut terms: Vec<(&'static str, Part)> = Vec::new();
    let mut last = false;
    for (column, sort, descending) in levels {
        if terms.iter().any(|(ordered, _)| *ordered == column) {
            continue;
        }
        last = descending;
        let mut sql = column.to_owned();
        if is_text(column) && !is_cursor {
            sql = collated_name(&sql, driver, table.sort_collation(&sort));
        }
        let direction = if descending { Direction::Desc } else { Direction::Asc };
        if is_nullable(column)
            && !is_cursor
            && let Some(first) = nulls_key(driver, direction, table.sort_nulls(&sort))
        {
            let missing = Part::new(driver, &format!("{sql} is null"), first == Direction::Desc);
            terms.push((column, missing));
        }
        terms.push((column, Part::new(driver, &sql, descending)));
    }
    if terms.first().is_none_or(|(column, _)| *column == key) {
        return None;
    }
    if !terms.iter().any(|(column, _)| *column == key) {
        terms.push((key, Part::new(driver, key, last)));
    }
    Some(terms)
}

impl Part {
    /// `sql` in a direction, with its NULLs where `driver` puts them.
    fn new(driver: Driver, sql: &str, descending: bool) -> Self {
        Self {
            sql: comparable(sql),
            descending,
            nulls_first: descending == (driver == Driver::Postgres),
        }
    }

    fn reversed(&self) -> Self {
        Self {
            sql: self.sql.clone(),
            descending: !self.descending,
            nulls_first: !self.nulls_first,
        }
    }

    fn is_expression(&self) -> bool {
        self.sql.contains(' ')
    }

    /// The part as a migration writes it.
    fn spelled(&self) -> String {
        let mut sql = match self.sql.split_once(" using utf8mb4 ") {
            Some((text, rest)) => format!(
                "convert({} using utf8mb4) {rest}",
                text.strip_prefix("convert").unwrap_or(text)
            ),
            None => self.sql.replace(" collate c", " collate \"C\""),
        };
        if self.is_expression() {
            sql = format!("({sql})");
        }
        if self.descending {
            sql.push_str(" desc");
        }
        sql
    }

    /// Whether this part of an index holds `term`. SQLite's catalog names no expression.
    fn holds(&self, term: &Self) -> bool {
        self == term || (self.sql.is_empty() && term.is_expression() && self.descending == term.descending)
    }
}

/// `sql` as two spellings of one column or expression compare: in lower case, without quotes and
/// parentheses, which the engines' catalogs write in their own way.
fn comparable(sql: &str) -> String {
    sql.chars()
        .filter(|character| !matches!(character, '"' | '`' | '(' | ')'))
        .collect::<String>()
        .trim()
        .to_lowercase()
}

impl DefaultOrder {
    /// The index that would hold the order for a list whose every query compares the `scope` columns
    /// with one value, or `None` when one does already, or when the engine has no such index: MariaDB
    /// indexes no expression.
    pub(super) fn missing_index(&self, scope: &[&str]) -> Option<String> {
        let is_impossible = self.driver == Driver::MariaDb && self.terms.iter().any(Part::is_expression);
        if is_impossible || self.indexes.iter().any(|index| self.reads(index, scope)) {
            return None;
        }
        let parts: Vec<String> = scope
            .iter()
            .map(|column| (*column).to_owned())
            .chain(self.terms.iter().map(Part::spelled))
            .collect();
        Some(parts.join(", "))
    }

    /// Whether `index` holds the order's terms one after the other, forward or backward, behind the
    /// columns that every query of the list compares with one value, those of `scope` among them.
    fn reads(&self, index: &Index, scope: &[&str]) -> bool {
        let is_null = |sql: &str| self.null.contains(&sql);
        if let Some(predicate) = &index.predicate
            && !predicate.strip_suffix(" is null").is_some_and(is_null)
        {
            return false;
        }
        // Postgres doesn't take an index's rows of one NULL as rows in the order of its next column.
        let is_fixed = |part: &&Part| {
            let column = part.sql.as_str();
            scope.contains(&column)
                || self.equal.contains(&column)
                || (self.driver != Driver::Postgres && is_null(column))
        };
        let fixed = index.parts.iter().take_while(is_fixed).count();
        let (fixed, rest) = index.parts.split_at(fixed);
        if !scope.iter().all(|column| fixed.iter().any(|part| part.sql == *column)) {
            return false;
        }
        let mut rest = rest.to_vec();
        // Every index of InnoDB and SQLite ends in the key.
        if self.driver != Driver::Postgres && !rest.iter().any(|part| part.sql == self.key) {
            rest.push(Part::new(self.driver, self.key, false));
        }
        let mut terms = self.terms.as_slice();
        // A unique index leaves no ties for the key to break.
        if index.unique && rest.len() < terms.len() {
            terms = &terms[..terms.len() - 1];
        }
        rest.len() >= terms.len()
            && (rest.iter().zip(terms).all(|(part, term)| part.holds(term))
                || rest.iter().zip(terms).all(|(part, term)| part.holds(&term.reversed())))
    }
}

/// The indexes of `table`, with the direction of each part, which laravel-rust's
/// `schema().indexes(..)` leaves out.
async fn indexes(connection: &Connection, table: &str) -> laravel::Result<Vec<Index>> {
    let driver = connection.driver();
    let query = match driver {
        Driver::Postgres => connection
            .query(
                "select ic.relname::text, i.indisunique::int, pg_get_expr(i.indpred, i.indrelid), \
                 coalesce(a.attname::text, pg_get_indexdef(i.indexrelid, k.n, true)) \
                 || case when exists (select 1 from pg_collation c where c.oid = i.indcollation[k.n - 1] \
                 and c.oid is distinct from a.attcollation and c.collname = 'C') then ' collate c' else '' end, \
                 coalesce(pg_index_column_has_property(i.indexrelid, k.n, 'desc'), false)::int, \
                 coalesce(pg_index_column_has_property(i.indexrelid, k.n, 'nulls_first'), false)::int \
                 from pg_index i join pg_class ic on ic.oid = i.indexrelid \
                 cross join lateral generate_series(1, i.indnkeyatts::int) as k(n) \
                 left join pg_attribute a on a.attrelid = i.indrelid and a.attnum = i.indkey[k.n - 1] \
                 where i.indrelid = to_regclass($1) and i.indisvalid order by 1, k.n",
            )
            .bind(quote_column(driver, table)),
        Driver::MySql => connection
            .query(
                "select index_name, (non_unique = 0), null, cast(coalesce(concat(column_name, \
                 if(sub_part is null, '', ' prefix')), expression) as char), (collation <=> 'D'), (collation <=> 'A') \
                 from information_schema.statistics where table_schema = database() and table_name = ? \
                 order by index_name, seq_in_index",
            )
            .bind(table.to_owned()),
        Driver::MariaDb => connection
            .query(
                "select index_name, (non_unique = 0), null, \
                 cast(concat(column_name, if(sub_part is null, '', ' prefix')) as char), \
                 (collation <=> 'D'), (collation <=> 'A') \
                 from information_schema.statistics where table_schema = database() and table_name = ? \
                 order by index_name, seq_in_index",
            )
            .bind(table.to_owned()),
        Driver::Sqlite => connection
            .query(
                "select l.name, l.\"unique\", case when l.partial then (select lower(sql) from sqlite_master \
                 where type = 'index' and name = l.name) end, coalesce(x.name, '') \
                 || case upper(x.coll) when 'NOCASE' then ' collate nocase' else '' end, x.\"desc\", 1 - x.\"desc\" \
                 from pragma_index_list(?) l, pragma_index_xinfo(l.name) x where x.key = 1 order by l.name, x.seqno",
            )
            .bind(table.to_owned()),
    };
    let mut indexes: Vec<(String, Index)> = Vec::new();
    for row in query.select().await? {
        let name: String = row.try_get(0)?;
        if indexes.last().is_none_or(|(last, _)| *last != name) {
            let predicate: Option<String> = row.try_get(2)?;
            let index = Index {
                unique: row.try_get::<i64>(1)? != 0,
                predicate: predicate.map(|sql| comparable(sql.rsplit("where ").next().unwrap_or_default())),
                parts: Vec::new(),
            };
            indexes.push((name, index));
        }
        if let Some((_, index)) = indexes.last_mut() {
            index.parts.push(Part {
                sql: comparable(&row.try_get::<String>(3)?),
                descending: row.try_get::<i64>(4)? != 0,
                nulls_first: row.try_get::<i64>(5)? != 0,
            });
        }
    }
    Ok(indexes.into_iter().map(|(_, index)| index).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::{Collation, Nulls, Sort, SortDirection, Table, TextColumn};

    const ENGINES: [Driver; 4] = [Driver::Postgres, Driver::MySql, Driver::MariaDb, Driver::Sqlite];

    /// The list of posts by title, then the newest body first, whose body may be missing.
    fn order(driver: Driver, indexes: Vec<Index>) -> DefaultOrder {
        let table: TableSpec = Table::<Post>::new()
            .default_sort_by([Sort::asc(Post::TITLE), Sort::desc(Post::BODY)])
            .into();
        let query = TableQuery::parse("").apply_defaults(&table.to_schema(), "");
        let terms = terms(&table, &query, driver, "id", |name| name == "body", |_| false);
        DefaultOrder {
            driver,
            key: "id",
            equal: Vec::new(),
            null: vec!["deleted_at"],
            terms: terms.into_iter().flatten().map(|(_, part)| part).collect(),
            indexes,
        }
    }

    fn index(driver: Driver, parts: &[(&str, bool)]) -> Index {
        Index {
            unique: false,
            predicate: None,
            parts: parts
                .iter()
                .map(|(sql, descending)| Part::new(driver, sql, *descending))
                .collect(),
        }
    }

    #[test]
    fn the_missing_index_holds_the_scope_the_order_and_the_key() {
        for (driver, expected) in [
            (Driver::Postgres, "user_id, title, (body is null), body desc, id desc"),
            (Driver::MySql, "user_id, title, body desc, id desc"),
            (Driver::MariaDb, "user_id, title, body desc, id desc"),
            (Driver::Sqlite, "user_id, title, body desc, id desc"),
        ] {
            let unindexed = order(driver, vec![index(driver, &[("user_id", false), ("title", false)])]);
            assert_eq!(
                unindexed.missing_index(&["user_id"]).as_deref(),
                Some(expected),
                "{driver:?}"
            );
        }
    }

    #[test]
    fn an_index_is_read_forward_and_backward_behind_the_scope() {
        for driver in ENGINES {
            let missing = |descending| match driver {
                Driver::Postgres => vec![("(body IS NULL)", descending)],
                _ => Vec::new(),
            };
            let forward = [
                vec![("user_id", false), ("title", false)],
                missing(false),
                vec![("body", true), ("id", true)],
            ];
            let backward = [
                vec![("user_id", false), ("title", true)],
                missing(true),
                vec![("body", false), ("id", false)],
            ];
            let mixed = [
                vec![("user_id", false), ("title", false)],
                missing(false),
                vec![("body", false), ("id", false)],
            ];
            for (parts, is_read) in [(forward, true), (backward, true), (mixed, false)] {
                let order = order(driver, vec![index(driver, &parts.concat())]);
                assert_eq!(
                    order.missing_index(&["user_id"]).is_none(),
                    is_read,
                    "{driver:?}: {parts:?}"
                );
                assert!(order.missing_index(&["title"]).is_some(), "{driver:?}: another scope");
            }
        }
    }

    #[test]
    fn a_partial_index_holds_the_list_that_keeps_to_its_rows() {
        let parts = [
            ("title", false),
            ("(body is null)", false),
            ("body", true),
            ("id", true),
        ];
        let on = |predicate: &str| Index {
            predicate: Some(predicate.to_owned()),
            ..index(Driver::Postgres, &parts)
        };
        assert_eq!(
            order(Driver::Postgres, vec![on("deleted_at is null")]).missing_index(&[]),
            None
        );
        assert!(
            order(Driver::Postgres, vec![on("archived_at is null")])
                .missing_index(&[])
                .is_some()
        );
    }

    #[test]
    fn only_postgres_needs_the_key_in_an_index() {
        let by_title = |driver| {
            let table: TableSpec = Table::<Post>::new().default_sort_by([Sort::asc(Post::TITLE)]).into();
            let query = TableQuery::parse("").apply_defaults(&table.to_schema(), "");
            DefaultOrder {
                terms: terms(&table, &query, driver, "id", |_| false, |_| false)
                    .into_iter()
                    .flatten()
                    .map(|(_, part)| part)
                    .collect(),
                ..order(driver, vec![index(driver, &[("title", false)])])
            }
        };
        for driver in ENGINES {
            let mut order = by_title(driver);
            assert_eq!(
                order.missing_index(&[]).is_some(),
                driver == Driver::Postgres,
                "{driver:?}"
            );
            order.indexes[0].unique = true;
            assert_eq!(
                order.missing_index(&[]),
                None,
                "{driver:?}: a unique title leaves no ties"
            );
        }
    }

    #[test]
    fn mariadb_is_asked_for_no_index_on_an_expression() {
        let table: TableSpec = Table::<Post>::new()
            .columns([TextColumn::new(Post::BODY).sortable().sort_nulls(Nulls::Last)])
            .default_sort_by([Sort::asc(Post::BODY)])
            .into();
        let query = TableQuery::parse("").apply_defaults(&table.to_schema(), "");
        for (driver, expected) in [
            (Driver::Postgres, Some("body, id")),
            (Driver::MySql, Some("(body is null), body, id")),
            (Driver::MariaDb, None),
        ] {
            let order = DefaultOrder {
                terms: terms(&table, &query, driver, "id", |_| true, |_| false)
                    .into_iter()
                    .flatten()
                    .map(|(_, part)| part)
                    .collect(),
                ..order(driver, Vec::new())
            };
            assert_eq!(order.missing_index(&[]).as_deref(), expected, "{driver:?}");
        }
    }

    #[test]
    fn a_binary_order_is_spelled_as_the_query_writes_it() {
        let table: TableSpec = Table::<Post>::new()
            .columns([TextColumn::new(Post::TITLE)
                .sortable()
                .sort_collation(Collation::Binary)])
            .default_sort_by([Sort::asc(Post::TITLE)])
            .into();
        let query = TableQuery::parse("").apply_defaults(&table.to_schema(), "");
        for (driver, expected) in [
            (Driver::Postgres, "(title collate \"C\"), id"),
            (Driver::MySql, "(convert(title using utf8mb4) collate utf8mb4_bin), id"),
        ] {
            let order = DefaultOrder {
                terms: terms(&table, &query, driver, "id", |_| false, |_| true)
                    .into_iter()
                    .flatten()
                    .map(|(_, part)| part)
                    .collect(),
                ..order(driver, Vec::new())
            };
            assert_eq!(order.missing_index(&[]).as_deref(), Some(expected), "{driver:?}");
        }
    }

    #[test]
    fn the_keys_own_order_and_a_closures_need_no_index() {
        let by_key = Table::<Post>::new();
        let by_closure = Table::<Post>::new().default_sort_by([Sort::named("newest", SortDirection::Asc)]);
        for table in [by_key, by_closure].map(TableSpec::from) {
            let query = TableQuery::parse("").apply_defaults(&table.to_schema(), "");
            let terms = terms(&table, &query, Driver::Postgres, "id", |_| false, |_| false);
            assert_eq!(terms, None);
        }
    }
}
