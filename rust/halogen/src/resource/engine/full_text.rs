use laravel::db::{
    self, AssertSqlSafe, Builder, Condition, Connection, Direction, Driver, Raw, Search, col, expr, raw, sub,
};

use super::model::ModelFacts;
use super::query::ModelQuery;
use crate::table::search::{Place, fts_table, fts5_query, mysql_full_text, postgres_full_text_query, quote_identifier};
use crate::table::{SearchMode, TableSpec};

// The condition that the model's text `columns` hold every one of `terms` in their full-text index: `db::search` on MySQL
// and MariaDB, on Postgres the `tsvector` of the columns or the table's `search_vector`, and on SQLite, which
// `db::search` doesn't run on (U30), the FTS5 table whose rows are the model's by key, filtered to `columns`, so that a
// column of the index withheld from the user matches nothing. MySQL's and MariaDB's index holds no short word, which the
// text of a column contains instead. `None` when there is no column or no word to look for.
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
                    .map(|name| {
                        model.text_matches(model.column(name), &term, true, SearchMode::Contains, Place::Within)
                    })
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
    let fts = fts_table(model.table);
    let matches = fts_matches(&fts, words);
    let rows = connection.table(fts).select((raw!("rowid"),)).filter(matches);
    Ok(Some(model.key_column().is_in(rows)))
}

// An FTS5 table names itself as the column that `match` searches.
fn fts_matches(table: &str, words: String) -> Raw {
    let index = col(table);
    raw!("{index} match {words}")
}

// A search of the words of a full-text index on Postgres, MySQL and MariaDB.
enum Index {
    Columns(Search),
    // `document @@ query`, since `db::search` gives `to_tsquery`, which alone matches a word's start, no mode.
    Vector { document: Raw, query: Raw },
}

impl Index {
    // `None` on SQLite, and when MySQL's index holds none of the words.
    fn of(model: &ModelFacts, table: &TableSpec, columns: &[&str], terms: &[String], driver: Driver) -> Option<Self> {
        match driver {
            Driver::Postgres => {
                // A literal, which an index of the columns' own `tsvector` needs to match its expression.
                let language = table.full_text_language().unwrap_or("english").replace('\'', "''");
                let document = if table.has_search_vector() {
                    "search_vector".to_owned()
                } else {
                    vector_of(&language, columns.iter().map(|name| model.qualified(name)))
                };
                let (document, language) = (
                    raw!(AssertSqlSafe(document)),
                    raw!(AssertSqlSafe(format!("'{language}'"))),
                );
                let words = postgres_full_text_query(terms);
                Some(Self::Vector {
                    document,
                    query: raw!("to_tsquery({language}, {words})"),
                })
            }
            Driver::MySql | Driver::MariaDb => {
                let words = mysql_full_text(terms).query;
                let columns = columns.iter().map(|name| model.qualified(name));
                (!words.is_empty()).then(|| Self::Columns(db::search(columns, words).boolean()))
            }
            Driver::Sqlite => None,
        }
    }

    fn matches(self) -> Condition {
        match self {
            Self::Columns(search) => search.into(),
            Self::Vector { document, query } => raw!("{document} @@ {query}").into(),
        }
    }
}

// The expression that `full_text` of a migration indexes (U65): a null column would make the whole vector null.
fn vector_of(language: &str, columns: impl Iterator<Item = String>) -> String {
    columns
        .map(|column| {
            format!(
                "to_tsvector('{language}', coalesce({}, ''))",
                quote_identifier(&column, '"')
            )
        })
        .collect::<Vec<_>>()
        .join(" || ")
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
        return Ok(Index::of(model, table, columns, &terms, driver).map(|index| {
            let scored = match index {
                Index::Columns(search) => rows
                    .select((key, search.relevance().alias(RANKED_SCORE)))
                    .filter(search),
                Index::Vector { document, query } => rows
                    .select((key, raw!("ts_rank({document}, {query})").alias(RANKED_SCORE)))
                    .filter(raw!("{document} @@ {query}")),
            };
            Relevance {
                // An order keeps PostgreSQL from pulling the scores up into the page's join, where a nested loop, the
                // plan of statistics that count no row, would scan the table again for each record. It sorts them once
                // instead and reads the sort again, a whole one, since no index holds a score.
                scored: if driver == Driver::Postgres {
                    scored.order_by(col(RANKED_SCORE).order(Direction::Desc))
                } else {
                    scored
                },
                direction: Direction::Desc,
            }
        }));
    }
    let words = fts5_query(columns, &terms);
    if words.is_empty() {
        return Ok(None);
    }
    let fts = fts_table(model.table);
    let matches = fts_matches(&fts, words);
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
    let mut others = Vec::new();
    if terms.iter().all(|term| !term.is_empty()) {
        if terms.len() == 1 {
            others.extend(terms.into_iter().flatten());
        } else if !terms.is_empty() {
            let mut every = Vec::with_capacity(terms.len());
            for term in terms {
                every.push(keys.any(None, term).await?);
            }
            others.push(db::all(every));
        }
    }
    keys.any(full_text, others).await
}

const FOUND: &str = "halogen_found";
const FOUND_KEY: &str = "halogen_found_key";
const FOUND_BRANCH: &str = "halogen_found_branch";

// The most keys of the records found outside a full-text index that a search on PostgreSQL matches beside the index:
// each row of a page that the index's bitmap lost is compared with each of them.
const MAX_OTHER_KEYS: i64 = 1_000;

// The first and the last of a search's conditions that found a key, the keys' type, all the keys, and those that the
// conditions beside the index found.
type Found = (Option<i32>, Option<i32>, Option<String>, Option<String>, Option<String>);

// The keys of a table's records that meet any of a search's conditions.
struct Keys<'a> {
    table: &'a str,
    key: &'a str,
    // On PostgreSQL, the connection that reads them before the list does.
    read: Option<Connection>,
}

impl Keys<'_> {
    // No engine reads a full-text index and another one for the two sides of an `or`, where each condition alone reads
    // its own: the records are those of a union of the conditions, the index's first. The union is a table of the
    // subquery rather than the subquery itself, since MySQL joins the keys of a single `select` alone. PostgreSQL may
    // run that table again for each row that it joins it to, as statistics that count no row lead it to, so there one
    // query reads the keys that each condition finds. The list matches them as one array, which PostgreSQL plans for as
    // ten keys once a statement settles on the plan for any values, so a search reads its records by the keys alone
    // when it has to: a search whose keys all come from one condition matches that condition, as a search of one
    // condition does, and a search whose index finds records beside at most `MAX_OTHER_KEYS` others matches the index
    // or those keys, which PostgreSQL reads from the index and the key's.
    async fn any(&self, index: Option<Condition>, others: Vec<Condition>) -> laravel::Result<Condition> {
        let beside_index = index.is_some();
        let mut conditions: Vec<Condition> = index.into_iter().chain(others).collect();
        if conditions.len() < 2 {
            return Ok(conditions.pop().unwrap_or_else(|| db::any(conditions)));
        }
        let key = format!("{}.{}", self.table, self.key);
        let in_union = |conditions: &[Condition]| {
            col(&key).is_in(
                db::table(sub(self.union(&key, conditions, false), FOUND)).select([format!("{FOUND}.{FOUND_KEY}")]),
            )
        };
        let Some(connection) = &self.read else {
            return Ok(in_union(&conditions));
        };
        let (found_key, branch) = (format!("{FOUND}.{FOUND_KEY}"), format!("{FOUND}.{FOUND_BRANCH}"));
        let beside = format!(
            "min({branch}) = 0 and count(distinct {found_key}) filter (where {branch} > 0) <= {MAX_OTHER_KEYS}"
        );
        let (keys, others) = if beside_index {
            (
                format!(
                    "case when min({branch}) = max({branch}) or ({beside}) then null \
                     else cast(array_agg(distinct {found_key}) as text) end"
                ),
                format!(
                    "case when {beside} then cast(array_agg(distinct {found_key}) filter (where {branch} > 0) as text) end"
                ),
            )
        } else {
            (
                format!(
                    "case when min({branch}) = max({branch}) then null \
                     else cast(array_agg(distinct {found_key}) as text) end"
                ),
                "cast(null as text)".to_owned(),
            )
        };
        let found: Option<Found> = connection
            .table(sub(self.union(&key, &conditions, true), FOUND))
            .select((
                raw!(AssertSqlSafe(format!("min({branch})"))).alias("first"),
                raw!(AssertSqlSafe(format!("max({branch})"))).alias("last"),
                raw!(AssertSqlSafe(format!("min(cast(pg_typeof({found_key}) as text))"))).alias("kind"),
                raw!(AssertSqlSafe(keys)).alias("keys"),
                raw!(AssertSqlSafe(others)).alias("others"),
            ))
            .first()
            .await?;
        let Some((Some(first), Some(last), Some(kind), keys, others)) = found else {
            return Ok(db::any(Vec::<Condition>::new()));
        };
        if first == last {
            return Ok(conditions.swap_remove(usize::try_from(first).unwrap_or_default()));
        }
        // The array is a subquery's, which PostgreSQL reads once, where a cast alone parses the bound text again for
        // each row that a filter, rather than an index, compares with it.
        let any_of = |keys: String| -> Option<Condition> {
            let keys = match kind.as_str() {
                "bigint" => raw!("any(cast((select cast({keys} as bigint[])) as bigint[]))"),
                "integer" => raw!("any(cast((select cast({keys} as integer[])) as integer[]))"),
                "smallint" => raw!("any(cast((select cast({keys} as smallint[])) as smallint[]))"),
                "uuid" => raw!("any(cast((select cast({keys} as uuid[])) as uuid[]))"),
                "text" | "character varying" => raw!("any(cast((select cast({keys} as text[])) as text[]))"),
                "character" => raw!("any(cast((select cast({keys} as bpchar[])) as bpchar[]))"),
                _ => return None,
            };
            Some(col(&key).eq(keys))
        };
        let found = match (others, keys) {
            (Some(others), _) => any_of(others).map(|others| conditions.swap_remove(0) | others),
            (None, Some(keys)) => any_of(keys),
            (None, None) => Some(db::any(Vec::<Condition>::new())),
        };
        Ok(found.unwrap_or_else(|| in_union(&conditions)))
    }

    // The keys of the records that each of `conditions` finds. Tagged, the union keeps a key once for each condition
    // that finds it, beside the condition's place.
    fn union(&self, key: &str, conditions: &[Condition], tagged: bool) -> Builder {
        let branches = conditions.iter().enumerate().map(|(branch, condition)| {
            let rows = db::table(self.table);
            let rows = if tagged {
                rows.select((
                    col(key).alias(FOUND_KEY),
                    raw!(AssertSqlSafe(branch.to_string())).alias(FOUND_BRANCH),
                ))
            } else {
                rows.select([col(key).alias(FOUND_KEY)])
            };
            rows.filter(condition.clone())
        });
        if tagged {
            db::union_all(branches)
        } else {
            db::union(branches)
        }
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
