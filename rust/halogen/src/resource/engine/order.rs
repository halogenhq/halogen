use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

use laravel::db::{self, Builder, Condition, Direction, Driver, Expr, raw};
use serde_json::Value;

use super::full_text::{Relevance, ranked};
use super::model::ModelFacts;
use super::query::ModelQuery;
use super::search::table_relevance;
use super::viewer::Viewer;
use crate::form::translatable::{TranslationDriver, driver, related_text, shown_or_own, title_locale};
use crate::model_database::translation;
use crate::resource::TableQuery;
use crate::table::{Collation, Column, Nulls, RelationValue, SortCallback, SortTarget, TableSpec};

/// The conditions on the related records that a list shows and totals, by relation: those out of the trash of the
/// related model's resource in the panel and, in a list that tenants share, the current tenant's.
#[derive(Clone, Default)]
pub struct ShownRelated {
    rows: Vec<Related>,
    // The columns of related records that the panel's driver translates, by the names that the table gives them.
    translated: Vec<&'static str>,
    driver: Option<Arc<dyn TranslationDriver>>,
    // The content locale that the list shows, in which an export's rows read after the request ends too.
    locale: String,
}

impl fmt::Debug for ShownRelated {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ShownRelated")
            .field("rows", &self.rows)
            .field("translated", &self.translated)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug)]
struct Related {
    relation: &'static str,
    is_belongs_to: bool,
    shown: Option<Condition>,
    counted: Option<Condition>,
}

impl ShownRelated {
    /// Those of the relations of `model` for `viewer`.
    ///
    /// # Errors
    ///
    /// Fails when no panel serves the request.
    pub async fn read(model: &ModelFacts, viewer: &dyn Viewer) -> laravel::Result<Self> {
        let mut rows = Vec::new();
        for relation in &model.relations {
            let counted = viewer.counted(relation.related.into(), model.tenant_ownership).await?;
            let is_belongs_to = model.foreign_key(relation.name()).is_some();
            rows.push(Related {
                relation: relation.name(),
                is_belongs_to,
                // A `#[belongs_to]` relation names its record in the trash too.
                shown: if is_belongs_to {
                    viewer
                        .of_tenant(relation.related.into(), model.tenant_ownership)
                        .await?
                } else {
                    counted.clone()
                },
                counted,
            });
        }
        let mut translated = Vec::new();
        for shown in &model.relation_columns {
            if let (Some(relation), Some(column)) = (model.relation(shown.relation()), &shown.column)
                && title_locale(relation.related.into(), column.name()).await.is_some()
            {
                translated.push(shown.key());
            }
        }
        let driver = if translated.is_empty() { None } else { driver().await };
        Ok(Self {
            rows,
            translated,
            driver,
            locale: shown_or_own(),
        })
    }

    // What the list shows of `held`, what the related records hold of the column that the table names `name`.
    pub(super) fn text(&self, name: &str, held: Value) -> Value {
        match &self.driver {
            Some(driver) if self.translates(name) => related_text(&**driver, &self.locale, held),
            _ => held,
        }
    }

    // Whether the panel's driver translates the related records' column that the table names `name`.
    pub(crate) fn translates(&self, name: &str) -> bool {
        self.translated.contains(&name)
    }

    pub(crate) fn shown(&self, relation: &str) -> Option<Condition> {
        self.find(relation)?.shown.clone()
    }

    // Whether the list may leave out the record that the `#[belongs_to]` relation `relation` names.
    pub(crate) fn may_hide(&self, relation: &str) -> bool {
        self.find(relation)
            .is_some_and(|related| related.is_belongs_to && related.shown.is_some())
    }

    pub(crate) fn counted(&self, relation: &str) -> Option<Condition> {
        self.find(relation)?.counted.clone()
    }

    fn find(&self, relation: &str) -> Option<&Related> {
        self.rows.iter().find(|related| related.relation == relation)
    }
}

// The order of a table's group and sort: the group's labels and column, and a group by a related record's foreign key,
// then a full-text search's relevance, then each level of the sort, by its columns or its named sort's closure, then the
// key unless a level holds it. The key breaks ties, so that every record has one place in the order and pages neither
// repeat nor skip records that sort alike.
#[derive(Clone)]
pub(crate) struct Sort<'m> {
    model: &'m ModelFacts,
    levels: Vec<Level>,
    pub(super) related: ShownRelated,
    driver: Driver,
    // The translatable columns, and those of related records that the panel's driver translates, which order by their
    // value in the request's content locale.
    translated: Vec<&'static str>,
    locale: Option<String>,
    // The foreign key that a group by a related record orders by, with the group's column, whose joined table holds the
    // key of the record that the list shows, or NULL.
    grouped: Option<(&'static str, &'static str)>,
}

#[derive(Clone)]
struct Level {
    name: String,
    direction: Direction,
    // None orders by the column alone.
    ordering: Option<Ordering>,
    by: By,
}

#[derive(Clone)]
enum By {
    // The column of the level's name.
    Column,
    // A named sort's `query_with`.
    Query(SortCallback),
    // Whether the column of the level's name holds each of these values, in turn: a group's labels.
    Labels(Vec<Value>),
    // How relevant each record is to a full-text search.
    Relevance(Box<Relevance>),
}

// How a sort orders a column beyond its direction (D41).
#[derive(Clone, Copy)]
struct Ordering {
    nulls: Nulls,
    collation: Collation,
    driver: Driver,
}

impl<'m> Sort<'m> {
    pub(crate) fn of(
        model: &'m ModelFacts,
        table: &TableSpec,
        query: &TableQuery,
        related: ShownRelated,
    ) -> laravel::Result<Self> {
        let driver = model.connection()?.driver();
        // A cursor compares the columns as they are, so a cursor-paginated table orders by them alone, never by an
        // expression.
        let cursor = table.pagination_mode().is_cursor();
        let ordering = |sort: &str| {
            (!cursor).then(|| Ordering {
                nulls: table.sort_nulls(sort),
                collation: table.sort_collation(sort),
                driver,
            })
        };
        let mut levels = Vec::new();
        let mut grouped = None;
        if let Some(group) = table.group_order(query) {
            let direction = direction(group.descending);
            let level = |name: &str, ordering, by| Level {
                name: name.to_owned(),
                direction,
                ordering,
                by,
            };
            if !group.labels.is_empty() {
                levels.push(level(group.column, None, By::Labels(group.labels)));
            }
            levels.push(level(group.column, ordering(group.column), By::Column));
            // Two related records of one title are two groups.
            if let Some(foreign) = group.relation.and_then(|relation| model.foreign_key(relation)) {
                levels.push(level(foreign.name, None, By::Column));
                grouped = group
                    .relation
                    .filter(|relation| related.may_hide(relation))
                    .map(|_| (foreign.name, group.column));
            }
        }
        // A full-text search orders what its index finds by relevance while the list asks for no sort, and the table's
        // default sort orders the records found elsewhere.
        let mut sort = Cow::Borrowed(&query.sort);
        if let Some(search) = &query.search
            && query.sort.is_empty()
            && table.orders_by_relevance(Some(search))
        {
            sort = Cow::Owned(table.default_sort_levels());
            if let Some(relevance) = table_relevance(model, table, search)? {
                levels.push(Level {
                    name: "relevance".to_owned(),
                    direction: relevance.direction,
                    ordering: None,
                    by: By::Relevance(Box::new(relevance)),
                });
            }
        }
        for level in sort.iter() {
            let direction = direction(level.descending);
            match table.sort_target(&level.name) {
                Some(SortTarget::Columns(names)) => {
                    for name in names {
                        if !orders_by_column(&levels, name) {
                            levels.push(Level {
                                name: name.to_owned(),
                                direction,
                                ordering: ordering(&level.name),
                                by: By::Column,
                            });
                        }
                    }
                }
                Some(SortTarget::Query(callback)) => levels.push(Level {
                    name: callback.name().to_owned(),
                    direction,
                    ordering: None,
                    by: By::Query(callback),
                }),
                None => {}
            }
        }
        if !orders_by_column(&levels, model.record().key) {
            // An engine's scores run in a direction of their own.
            let last = levels
                .iter()
                .rfind(|level| !matches!(level.by, By::Relevance(_)))
                .map_or(Direction::Asc, |level| level.direction);
            levels.push(Level {
                name: model.record().key.to_owned(),
                direction: last,
                ordering: None,
                by: By::Column,
            });
        }
        let translated = table
            .iter_columns()
            .filter(|column| column.is_translatable())
            .map(Column::name)
            .chain(related.translated.iter().copied())
            .collect();
        Ok(Self {
            model,
            levels,
            related,
            driver,
            translated,
            locale: crate::form::translatable::shown(),
            grouped,
        })
    }

    // Whether the order is by columns alone, which a keyset can page after a record by.
    pub(crate) fn is_keyset(&self) -> bool {
        self.levels.iter().all(|level| matches!(level.by, By::Column))
    }

    // Whether the order reads more than the model's own columns: a related record's column, the scores of a full-text
    // search, or a translation's value in its JSON column, which a cursor can only compare as a selected value.
    pub(crate) fn joins(&self) -> bool {
        self.levels.iter().any(|level| match level.by {
            By::Column => self.model.related_column(&level.name).is_some() || self.translation(&level.name).is_some(),
            By::Relevance(_) => true,
            By::Query(_) | By::Labels(_) => false,
        })
    }

    // The content locale whose value a sort by the translatable column `name` reads.
    fn translation(&self, name: &str) -> Option<&str> {
        self.locale.as_deref().filter(|_| self.translated.contains(&name))
    }

    // The order the other way round, which reads the last records of a keyset order first.
    pub(crate) fn reversed(&self) -> Self {
        let mut reversed = self.clone();
        for level in &mut reversed.levels {
            level.direction = opposite(level.direction);
            if let Some(ordering) = &mut level.ordering {
                ordering.nulls = opposite_nulls(ordering.nulls);
            }
        }
        reversed
    }

    // Fails when a named sort's closure takes another query.
    pub(crate) fn apply(&self, mut query: ModelQuery) -> laravel::Result<ModelQuery> {
        for level in &self.levels {
            query = match &level.by {
                By::Column => self
                    .column_term(level)
                    .order(self.driver, self.joined(query, &level.name)),
                By::Query(callback) => callback.apply(query, level.direction)?,
                By::Relevance(relevance) => ranked(self.model, query, relevance, level.direction),
                By::Labels(values) => self
                    .label_terms(level, values)
                    .fold(query, |query, term| term.order(self.driver, query)),
            };
        }
        Ok(query)
    }

    // The order as the terms that tell which of two records comes first, or `None` for one that only sorts records: a
    // named sort's closure and a search's relevance.
    pub(super) fn terms(&self) -> Option<Vec<Term>> {
        let mut terms = Vec::new();
        for (index, level) in self.levels.iter().enumerate() {
            // As the group's column, which the default sort orders by again.
            let is_repeated = self.levels[..index]
                .iter()
                .any(|before| matches!(before.by, By::Column) && before.name == level.name);
            match &level.by {
                By::Column if is_repeated => {}
                By::Column => terms.push(self.column_term(level)),
                By::Labels(values) => terms.extend(self.label_terms(level, values)),
                By::Query(_) | By::Relevance(_) => return None,
            }
        }
        Some(terms)
    }

    // `query` with the tables that `terms` read.
    pub(super) fn with_joins(&self, query: ModelQuery) -> ModelQuery {
        self.levels
            .iter()
            .filter(|level| matches!(level.by, By::Column))
            .fold(query, |query, level| self.joined(query, &level.name))
    }

    pub(super) fn driver(&self) -> Driver {
        self.driver
    }

    // The keys of `query`'s records in this order, which is by columns alone, with what a cursor reads of each row: the
    // value of every column of the order, under a name that tells one order's cursor from another's.
    pub(crate) fn cursor_keys(&self, query: ModelQuery) -> Builder {
        let key = self.model.key_column();
        let keys = self
            .levels
            .iter()
            .fold(query, |query, level| self.joined(query, &level.name))
            .select_column(key.clone())
            .select([key.alias(ROW_KEY)]);
        self.levels.iter().fold(keys, |keys, level| {
            let name = format!("halogen_by_{}", level.name);
            let value = self.target(&level.name, level.ordering);
            keys.add_select([value.alias(name.as_str())])
                .order_by(db::col(name).order(level.direction))
        })
    }

    fn column_term(&self, level: &Level) -> Term {
        let nulls = level.ordering.map(|ordering| ordering.nulls);
        Term {
            target: self.target(&level.name, level.ordering),
            direction: level.direction,
            nulls: nulls.unwrap_or_else(|| engine_nulls(self.driver, level.direction)),
            is_nullable: self.model.is_nullable(&level.name)
                || self.may_hide(&level.name)
                || self.translation(&level.name).is_some()
                || self.model.is_undeclared_optional_key(&level.name),
        }
    }

    // Whether the column `name` reads a related record that the list may leave out.
    fn may_hide(&self, name: &str) -> bool {
        self.grouped.is_some_and(|(foreign, _)| foreign == name)
            || self
                .model
                .related_column(name)
                .is_some_and(|(_, relation, _)| self.related.may_hide(relation.name()))
    }

    // The records of the first label first, each label's a run of its own.
    fn label_terms<'s>(&'s self, level: &'s Level, values: &'s [Value]) -> impl Iterator<Item = Term> + 's {
        let values: Box<dyn Iterator<Item = &Value>> = match level.direction {
            Direction::Asc => Box::new(values.iter()),
            Direction::Desc => Box::new(values.iter().rev()),
        };
        values
            .filter_map(|value| self.model.literal(&level.name, value.clone()))
            .map(|value| Term {
                target: db::expr(self.target(&level.name, None).eq(value)),
                direction: Direction::Desc,
                nulls: engine_nulls(self.driver, Direction::Desc),
                is_nullable: self.model.is_nullable(&level.name),
            })
    }

    // `query` with the related table that a sort by a relationship's column reads, joined under the column's name, so
    // that a relation to the model's own table, or two relations to one table, don't clash, and without the related
    // record's other columns, which a raw condition on the list could otherwise name.
    fn joined(&self, query: ModelQuery, name: &str) -> ModelQuery {
        let Some((shown, relation, column)) = self.model.related_column(name) else {
            return query;
        };
        let foreign = self
            .model
            .foreign_key(relation.name())
            .map_or("", |foreign| foreign.name);
        let mut values = db::table(relation.related_table);
        if let Some(shown) = self.related.shown(relation.name()) {
            values = values.filter(shown);
        }
        let values = values.select((db::col(relation.related_key).alias(RELATED_KEY), column.name()));
        query.left_join(
            db::sub(values, shown.key()),
            db::col(format!("{}.{RELATED_KEY}", shown.key())).eq(self.model.column(foreign)),
        )
    }

    // What a sort by the column `name` orders by: a relationship's joined column, a total's subquery, or the model's
    // column.
    fn target(&self, name: &str, ordering: Option<Ordering>) -> Expr {
        if let Some((_, group)) = self.grouped.filter(|(foreign, _)| *foreign == name) {
            return db::col(format!("{group}.{RELATED_KEY}"));
        }
        if let Some((shown, _, column)) = self.model.related_column(name) {
            let held = format!("{}.{}", shown.key(), column.name());
            return match self.translation(name) {
                Some(locale) => self.translated(&held, locale, ordering),
                None => self.collated(&held, name, ordering),
            };
        }
        if let Some(shown) = self.model.table_column(name)
            && let Some(relation) = self.model.relation(shown.relation())
        {
            let counted = self.related.counted(relation.name());
            if matches!(shown.value, RelationValue::Count) {
                return relation.count(counted);
            }
            if let Some(total) = shown.total(relation, counted) {
                return match ordering.map(|ordering| (ordering.collation, ordering.driver)) {
                    Some((collation, driver)) if shown.is_total_text() => collated(total, driver, collation),
                    _ => total,
                };
            }
        }
        if let Some(locale) = self.translation(name) {
            return self.translated(&self.model.qualified(name), locale, ordering);
        }
        self.collated(&self.model.qualified(name), name, ordering)
    }

    fn translated(&self, column: &str, locale: &str, ordering: Option<Ordering>) -> Expr {
        let text = translation(column, locale);
        match ordering {
            Some(ordering) => collated_translation(text, self.driver, ordering.collation),
            None => text,
        }
    }

    // Text in the collation that `ordering` asks for (D41).
    fn collated(&self, column: &str, name: &str, ordering: Option<Ordering>) -> Expr {
        match ordering.filter(|_| self.model.is_text(name)) {
            Some(ordering) => collated(db::col(column), ordering.driver, ordering.collation),
            None => db::col(column),
        }
    }
}

// One of the values that a record is ordered by, in turn.
#[derive(Clone)]
pub(super) struct Term {
    pub(super) target: Expr,
    pub(super) direction: Direction,
    pub(super) nulls: Nulls,
    // Whether the target can be NULL.
    pub(super) is_nullable: bool,
}

impl Term {
    // The term of the order the other way round.
    pub(super) fn reversed(self) -> Self {
        Self {
            direction: opposite(self.direction),
            nulls: opposite_nulls(self.nulls),
            ..self
        }
    }

    pub(super) fn order(self, driver: Driver, query: ModelQuery) -> ModelQuery {
        let query = match nulls_key(driver, self.direction, self.nulls).filter(|_| self.is_nullable) {
            Some(first) => query.order_by(db::expr(self.target.clone().is_null()).order(first)),
            None => query,
        };
        query.order_by(self.target.order(self.direction))
    }
}

const RELATED_KEY: &str = "halogen_related_key";

// The name that `Sort::cursor_keys` selects each key under.
pub(super) const ROW_KEY: &str = "halogen_key";

fn orders_by_column(levels: &[Level], name: &str) -> bool {
    levels
        .iter()
        .any(|level| matches!(level.by, By::Column) && level.name == name)
}

fn direction(descending: bool) -> Direction {
    if descending { Direction::Desc } else { Direction::Asc }
}

fn opposite(direction: Direction) -> Direction {
    match direction {
        Direction::Asc => Direction::Desc,
        Direction::Desc => Direction::Asc,
    }
}

fn opposite_nulls(nulls: Nulls) -> Nulls {
    match nulls {
        Nulls::First => Nulls::Last,
        Nulls::Last => Nulls::First,
    }
}

// The direction of an order by whether a column is NULL, before the column's own in `direction`, that puts its NULLs
// where `nulls` says. `None` where `driver` puts them there itself, as its indexes hold them: Postgres puts them last
// going up and first going down, and the other engines the other way round. The query builder names no place of its own
// for them (U22).
pub(crate) fn nulls_key(driver: Driver, direction: Direction, nulls: Nulls) -> Option<Direction> {
    match nulls {
        _ if nulls == engine_nulls(driver, direction) => None,
        Nulls::First => Some(Direction::Desc),
        Nulls::Last => Some(Direction::Asc),
    }
}

// Where `driver` puts the NULLs of a column in `direction` on its own.
fn engine_nulls(driver: Driver, direction: Direction) -> Nulls {
    if (direction == Direction::Desc) == (driver == Driver::Postgres) {
        Nulls::First
    } else {
        Nulls::Last
    }
}

// The text of the SQL with which `collated` orders the column `name`.
pub(crate) fn collated_name(name: &str, driver: Driver, collation: Collation) -> String {
    match (collation, driver) {
        (Collation::CaseInsensitive, Driver::Sqlite) => format!("{name} collate nocase"),
        (Collation::Binary, Driver::Postgres) => format!("{name} collate \"C\""),
        (Collation::Binary, Driver::MySql | Driver::MariaDb) => {
            format!("convert({name} using utf8mb4) collate utf8mb4_bin")
        }
        _ => name.to_owned(),
    }
}

// `text` in the collation that a sort compares a text column's values in on `driver`, as `collation` asks (D41). A
// captured name would sit in parentheses, which `collate` refuses.
fn collated(text: Expr, driver: Driver, collation: Collation) -> Expr {
    match (collation, driver) {
        (Collation::CaseInsensitive, Driver::Sqlite) => raw!("{text} collate nocase").into(),
        (Collation::Binary, Driver::Postgres) => raw!("{text} collate \"C\"").into(),
        (Collation::Binary, Driver::MySql | Driver::MariaDb) => {
            raw!("convert({text} using utf8mb4) collate utf8mb4_bin").into()
        }
        _ => text,
    }
}

// A translation's `text`, as `collated` orders a column's. MySQL's and MariaDB's JSON functions return their text in
// `utf8mb4_bin`, which tells case apart, so alphabetical order names their accent- and case-insensitive collation where a
// column would keep its own.
pub(super) fn collated_translation(text: Expr, driver: Driver, collation: Collation) -> Expr {
    match (collation, driver) {
        (Collation::CaseInsensitive, Driver::MySql) => raw!("{text} collate utf8mb4_0900_ai_ci").into(),
        (Collation::CaseInsensitive, Driver::MariaDb) => raw!("{text} collate utf8mb4_uca1400_ai_ci").into(),
        _ => collated(text, driver, collation),
    }
}

#[cfg(test)]
mod tests {
    use laravel::config::database::{ConnectionConfig, Database};
    use laravel::db::DatabaseManager;

    use super::*;

    #[tokio::test]
    async fn a_total_of_text_is_ordered_in_its_collation() -> laravel::Result<()> {
        let users = DatabaseManager::new(&Database::default(), "/")
            .connect(ConnectionConfig::new("postgres://localhost/halogen"))?
            .table("users");
        let total = raw!("select max(title) from posts").into();
        let sorted = users.order_by(collated(total, Driver::Postgres, Collation::Binary).asc());
        assert_eq!(
            sorted.to_sql()?.text(),
            r#"select * from "users" order by (select max(title) from posts) collate "C" asc"#
        );
        Ok(())
    }

    #[tokio::test]
    async fn a_binary_order_converts_a_column_of_another_character_set() -> laravel::Result<()> {
        let users = DatabaseManager::new(&Database::default(), "/")
            .connect(ConnectionConfig::new("postgres://localhost/halogen"))?
            .table("users");
        let sorted = users.order_by(collated(db::col("name"), Driver::MySql, Collation::Binary).asc());
        assert_eq!(
            sorted.to_sql()?.text(),
            r#"select * from "users" order by convert("name" using utf8mb4) collate utf8mb4_bin asc"#
        );
        Ok(())
    }

    #[test]
    fn nulls_are_ordered_apart_only_where_an_index_holds_them_at_the_other_end() {
        use Direction::{Asc, Desc};
        for (driver, direction, nulls, key) in [
            (Driver::Postgres, Desc, Nulls::Last, Some(Asc)),
            (Driver::Postgres, Asc, Nulls::Last, None),
            (Driver::Postgres, Asc, Nulls::First, Some(Desc)),
            (Driver::Postgres, Desc, Nulls::First, None),
            (Driver::MySql, Desc, Nulls::Last, None),
            (Driver::MySql, Asc, Nulls::Last, Some(Asc)),
            (Driver::MariaDb, Asc, Nulls::First, None),
            (Driver::MariaDb, Desc, Nulls::First, Some(Desc)),
            (Driver::Sqlite, Desc, Nulls::Last, None),
            (Driver::Sqlite, Asc, Nulls::Last, Some(Asc)),
        ] {
            assert_eq!(
                nulls_key(driver, direction, nulls),
                key,
                "{driver:?} {direction:?} {nulls:?}"
            );
        }
    }
}
