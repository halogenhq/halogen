use laravel::db::{
    self, AssertSqlSafe, Builder, Condition, Connection, Direction, Driver, Raw, Search, col, expr, raw, sub,
};

use super::model::ModelFacts;
use super::query::ModelQuery;
use crate::model_database::quote_column;
use crate::table::search::{fts_table, fts5_query, mysql_full_text, postgres_full_text_query};
use crate::table::{SearchMode, TableSpec};

// The condition that the model's text `columns` hold every one of `terms` in their full-text index: `db::search` on
// Postgres, MySQL and MariaDB, or the table's `search_vector` on Postgres, and on SQLite, which `db::search` doesn't run
// on (U30), the FTS5 table whose rows are the model's by key, filtered to `columns`, so that a column of the index
// withheld from the user matches nothing. MySQL's and MariaDB's index holds no short word, which the text of a column
// contains instead. `None` when there is no column or no word to look for.
pub(crate) fn full_text_match(
    model: &ModelFacts,
    table: &TableSpec,
    columns: &[&str],
    terms: &[String],
) -> laravel::Result<Option<Condition>> {
    if columns.is_empty() {
        return Ok(None);
    }
    let connection = model.connection()?;
    let driver = connection.driver();
    if driver != Driver::Sqlite {
        let mut conditions: Vec<Condition> = Index::of(model, table, columns, terms, driver)
            .map(Index::matches)
            .into_iter()
            .collect();
        if matches!(driver, Driver::MySql | Driver::MariaDb) {
            for term in mysql_full_text(terms).unindexed {
                let contains = columns
                    .iter()
                    .map(|name| model.text_matches(&model.qualified(name), &term, true, SearchMode::Contains))
                    .collect::<laravel::Result<Vec<_>>>()?;
                conditions.push(db::any(contains));
            }
        }
        return Ok((!conditions.is_empty()).then(|| db::all(conditions)));
    }
    let words = fts5_query(columns, terms);
    if words.is_empty() {
        return Ok(None);
    }
    let fts = quote_column(driver, &fts_table(model.table));
    let words = connection.escape(words.as_str())?;
    let key = quote_column(driver, &model.qualified(model.record().key));
    let matches = raw!(AssertSqlSafe(format!(
        "{key} in (select rowid from {fts} where {fts} match {})",
        words.as_str(),
    )));
    Ok(Some(matches.into()))
}

// A search of the words of a full-text index on Postgres, MySQL and MariaDB.
enum Index {
    Columns(Search),
    Vector { language: &'static str, words: String },
}

impl Index {
    // `None` on SQLite, and when MySQL's index holds none of the words.
    fn of(model: &ModelFacts, table: &TableSpec, columns: &[&str], terms: &[String], driver: Driver) -> Option<Self> {
        let language = table.full_text_language();
        let columns = columns.iter().map(|name| model.qualified(name));
        match driver {
            Driver::Postgres if table.has_search_vector() => Some(Self::Vector {
                language: language.unwrap_or("english"),
                words: postgres_full_text_query(terms),
            }),
            Driver::Postgres => {
                let search = db::search(columns, postgres_full_text_query(terms)).websearch();
                Some(Self::Columns(match language {
                    Some(language) => search.language(language),
                    None => search,
                }))
            }
            Driver::MySql | Driver::MariaDb => {
                let words = mysql_full_text(terms).query;
                (!words.is_empty()).then(|| Self::Columns(db::search(columns, words).boolean()))
            }
            Driver::Sqlite => None,
        }
    }

    fn matches(self) -> Condition {
        match self {
            Self::Columns(search) => search.into(),
            Self::Vector { language, words } => vector_matches(language, words).into(),
        }
    }
}

// `db::search` parses the columns for each row that it checks or ranks (U65), where the column holds them parsed. The
// language binds as text, which only Postgres turns into a configuration.
fn vector_matches(language: &str, words: String) -> Raw {
    raw!("search_vector @@ websearch_to_tsquery(cast(cast({language} as text) as regconfig), {words})")
}

fn vector_relevance(language: &str, words: String) -> Raw {
    raw!("ts_rank(search_vector, websearch_to_tsquery(cast(cast({language} as text) as regconfig), {words}))")
}

// How a full-text search ranks the records it finds: by the score that its index gives each row it matches, higher the
// more relevant on Postgres, MySQL and MariaDB, and lower on SQLite, whose score is FTS5's rank.
#[derive(Debug, Clone)]
pub(crate) struct Relevance {
    // The keys and the scores of the table's rows that the index matches, under every tenant: the join keeps the
    // records' own.
    scored: Builder,
    // The one that puts the most relevant records first.
    pub(crate) direction: Direction,
}

// `None` when there is no word to rank by.
pub(crate) fn relevance(
    model: &ModelFacts,
    table: &TableSpec,
    columns: &[&str],
    search: &str,
) -> laravel::Result<Option<Relevance>> {
    let terms = table.search_terms(search);
    if columns.is_empty() || terms.is_empty() {
        return Ok(None);
    }
    let connection = model.connection()?;
    let driver = connection.driver();
    if driver != Driver::Sqlite {
        let rows = connection.table(model.table);
        let key = model.key_column().alias(RANKED_KEY);
        return Ok(Index::of(model, table, columns, &terms, driver).map(|index| Relevance {
            scored: match index {
                Index::Columns(search) => rows
                    .select((key, search.relevance().alias(RANKED_SCORE)))
                    .filter(search),
                Index::Vector { language, words } => rows
                    .select((key, vector_relevance(language, words.clone()).alias(RANKED_SCORE)))
                    .filter(vector_matches(language, words)),
            },
            direction: Direction::Desc,
        }));
    }
    let words = fts5_query(columns, &terms);
    if words.is_empty() {
        return Ok(None);
    }
    let fts = fts_table(model.table);
    let matches = raw!(AssertSqlSafe(format!(
        "{} match {}",
        quote_column(driver, &fts),
        connection.escape(words.as_str())?.as_str(),
    )));
    Ok(Some(Relevance {
        // Distinct, a no-op on rowids, keeps SQLite from flattening the scores into the page's join
        // (rule 4 of its query flattener), which would run the match once per record: 62 s at 1M
        // posts, where the scores it materializes take 0.15 s.
        scored: connection
            .table(fts)
            .select((raw!("rowid").alias(RANKED_KEY), raw!("rank").alias(RANKED_SCORE)))
            .filter(matches)
            .distinct(),
        direction: Direction::Asc,
    }))
}

// `query`'s records, those that `relevance`'s index finds first, the most relevant first, then the others, such as the
// records that a search finds through an author's name, which the order's next levels order. The scores join the records
// by key, so that the database ranks the rows that the index finds and no other.
pub(crate) fn ranked(model: &ModelFacts, query: ModelQuery, relevance: &Relevance, direction: Direction) -> ModelQuery {
    let score = col(format!("{RANKED}.{RANKED_SCORE}"));
    query
        .left_join(
            sub(relevance.scored.clone(), RANKED),
            col(format!("{RANKED}.{RANKED_KEY}")).eq(model.key_column()),
        )
        .order_by(expr(score.clone().is_null()).order(Direction::Asc))
        .order_by(score.order(direction))
}

const RANKED: &str = "halogen_ranked";
const RANKED_KEY: &str = "halogen_ranked_key";
const RANKED_SCORE: &str = "halogen_ranked_score";

// The condition that a full-text search finds a record: its index does, by `full_text`, or the record meets a condition
// of each of `terms`, those of a term on the columns and the relations that the index doesn't cover. A term without one
// matches nothing there, which leaves the index alone.
pub(crate) async fn found(
    model: &ModelFacts,
    full_text: Option<Condition>,
    terms: Vec<Vec<Condition>>,
) -> laravel::Result<Condition> {
    let connection = model.connection()?;
    let keys = Keys {
        table: model.table,
        key: model.record().key,
        read: (connection.driver() == Driver::Postgres).then_some(connection),
    };
    found_in(&keys, full_text, terms).await
}

async fn found_in(
    keys: &Keys<'_>,
    full_text: Option<Condition>,
    terms: Vec<Vec<Condition>>,
) -> laravel::Result<Condition> {
    let mut branches: Vec<Condition> = full_text.into_iter().collect();
    if terms.iter().all(|term| !term.is_empty()) {
        if terms.len() == 1 {
            branches.extend(terms.into_iter().flatten());
        } else if !terms.is_empty() {
            let mut every = Vec::with_capacity(terms.len());
            for term in terms {
                every.push(keys.any(term).await?);
            }
            branches.push(db::all(every));
        }
    }
    keys.any(branches).await
}

const FOUND: &str = "halogen_found";
const FOUND_KEY: &str = "halogen_found_key";

// The keys of a table's records that meet any of a search's conditions.
struct Keys<'a> {
    table: &'a str,
    key: &'a str,
    // On PostgreSQL, the connection that reads them before the list does.
    read: Option<Connection>,
}

impl Keys<'_> {
    // No engine reads a full-text index and another one for the two sides of an `or`, where each condition alone reads
    // its own. The union is a table of the subquery rather than the subquery itself, since MySQL joins the keys of a
    // single `select` alone. PostgreSQL may run that table again for each row that it joins it to, as statistics that
    // count no row lead it to, so there one query reads the keys, which the list matches as one array.
    async fn any(&self, mut conditions: Vec<Condition>) -> laravel::Result<Condition> {
        if conditions.len() < 2 {
            return Ok(conditions.pop().unwrap_or_else(|| db::any(conditions)));
        }
        let key = format!("{}.{}", self.table, self.key);
        let union = db::union(conditions.into_iter().map(|condition| {
            db::table(self.table)
                .select([col(&key).alias(FOUND_KEY)])
                .filter(condition)
        }));
        let in_union =
            || col(&key).is_in(db::table(sub(union.clone(), FOUND)).select([format!("{FOUND}.{FOUND_KEY}")]));
        let Some(connection) = &self.read else {
            return Ok(in_union());
        };
        let found: Option<(Option<String>, Option<String>)> = connection
            .table(sub(union.clone(), FOUND))
            .select((
                raw!("cast(array_agg(halogen_found.halogen_found_key) as text)").alias("keys"),
                raw!("min(cast(pg_typeof(halogen_found.halogen_found_key) as text))").alias("kind"),
            ))
            .first()
            .await?;
        let Some((Some(keys), Some(kind))) = found else {
            return Ok(db::any(Vec::<Condition>::new()));
        };
        let keys = match kind.as_str() {
            "bigint" => raw!("any(cast({keys} as bigint[]))"),
            "integer" => raw!("any(cast({keys} as integer[]))"),
            "smallint" => raw!("any(cast({keys} as smallint[]))"),
            "uuid" => raw!("any(cast({keys} as uuid[]))"),
            "text" | "character varying" => raw!("any(cast({keys} as text[]))"),
            "character" => raw!("any(cast({keys} as bpchar[]))"),
            _ => return Ok(in_union()),
        };
        Ok(col(&key).eq(keys))
    }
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
            .is_in(db::table(sub(db::union(branches), "halogen_found")).select(["halogen_found.halogen_found_key"]))
    }

    fn same(condition: &Condition, expected: &Condition) {
        assert_eq!(format!("{condition:?}"), format!("{expected:?}"));
    }

    const POSTS: Keys<'static> = Keys {
        table: "posts",
        key: "id",
        read: None,
    };

    #[laravel::test]
    async fn a_search_that_the_index_alone_answers_reads_it_directly() -> laravel::Result<()> {
        same(&found_in(&POSTS, Some(by_text()), Vec::new()).await?, &by_text());
        let unmatched = vec![vec![by_author()], Vec::new()];
        same(&found_in(&POSTS, Some(by_text()), unmatched).await?, &by_text());
        Ok(())
    }

    #[laravel::test]
    async fn a_term_found_elsewhere_adds_the_keys_of_each_of_its_conditions() -> laravel::Result<()> {
        let found = found_in(&POSTS, Some(by_text()), vec![vec![by_author(), by_key()]]).await?;
        same(&found, &keys_of([by_text(), by_author(), by_key()]));
        Ok(())
    }

    #[laravel::test]
    async fn several_terms_found_elsewhere_are_all_met_by_one_record() -> laravel::Result<()> {
        let terms = vec![vec![by_author(), by_key()], vec![by_author()]];
        let both = keys_of([by_author(), by_key()]) & by_author();
        same(
            &found_in(&POSTS, Some(by_text()), terms).await?,
            &keys_of([by_text(), both]),
        );
        Ok(())
    }

    #[laravel::test]
    async fn a_search_that_nothing_matches_finds_nothing() -> laravel::Result<()> {
        same(
            &found_in(&POSTS, None, vec![Vec::new()]).await?,
            &db::any(Vec::<Condition>::new()),
        );
        Ok(())
    }
}
