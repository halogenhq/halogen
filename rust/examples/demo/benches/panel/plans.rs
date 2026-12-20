//! The plans of the queries that a case's request reads with, as the database explains them: the report keeps them
//! beside the case's numbers, and the run fails when a page or a count that counts on an index plans without it.
//!
//! A query listener sees a query's SQL with its placeholders, never its values. On PostgreSQL and SQLite, each plan is
//! the one the database makes without them. On PostgreSQL, that is the generic plan of the statement prepared with its
//! placeholders: a server plans a cached statement with its values for its first five runs, then runs the generic plan
//! from then on when it costs no more than those did (`plan_cache_mode`'s `auto`), so the generic plan is the one a
//! statement may settle on, not always the one it runs. On SQLite, it's `EXPLAIN QUERY PLAN` with each placeholder
//! bound to NULL. MySQL and MariaDB explain no statement without its values, which `mysql.rs` takes from the server:
//! each plan there is of the statement with the values it ran with, run again as a query under `EXPLAIN ANALYZE` with
//! what each node read. Those runs share the time of `BENCH_PLAN_SECONDS`, and a statement that needs more than is left
//! of it is explained without running. A statement's time is its time in the captured request, which executes it again
//! on the connection that prepared it, as every sample does: MariaDB may run it again with another plan than its first.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use laravel::db::{self, AssertSqlSafe, QueryInfo, Transaction};
use serde::{Deserialize, Serialize};

use crate::mysql::{Log, Open, Ran};

/// The read queries of the request that a case explains, while it runs.
static CAPTURED: Mutex<Option<Vec<Statement>>> = Mutex::new(None);

/// The prepared statements that the plans name, each its own.
static PREPARED: AtomicUsize = AtomicUsize::new(0);

/// A query that a case's request read with.
pub struct Statement {
    pub sql: String,
    /// What MySQL's and MariaDB's log says of it.
    pub ran: Option<Ran>,
    placeholders: usize,
    ms: f64,
}

#[derive(Serialize, Deserialize)]
pub struct Plan {
    /// The statement, with its placeholders.
    pub sql: String,
    /// How long the statement took in the request that the plan was taken from.
    pub ms: f64,
    /// The rows that the server read for it, on MySQL and MariaDB.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows_read: Option<u64>,
    /// The plan, a node per line, or nothing when the database couldn't explain the statement.
    pub lines: Vec<String>,
    /// Why the plan is the server's estimate, on the engines whose other plans ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated: Option<String>,
    /// Why the database couldn't explain the statement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Keeps `query` while a request's queries are captured, for the database's listener: the reads alone, since a
/// transaction's begin and commit and a write have no plan to read.
pub fn record(query: &QueryInfo) {
    if !query.read {
        return;
    }
    if let Ok(mut captured) = CAPTURED.lock()
        && let Some(statements) = captured.as_mut()
    {
        statements.push(Statement {
            sql: query.sql.clone(),
            ran: None,
            placeholders: query.bindings.len(),
            ms: query.elapsed.as_secs_f64() * 1000.0,
        });
    }
}

fn set(statements: Option<Vec<Statement>>) -> Option<Vec<Statement>> {
    let mut captured = CAPTURED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    std::mem::replace(&mut *captured, statements)
}

/// The rows that the server read for `statements`, when its log has them all.
pub fn rows_read(statements: &[Statement]) -> Option<u64> {
    statements
        .iter()
        .map(|statement| statement.ran.as_ref().map(|ran| ran.rows_read))
        .sum()
}

/// The capture of a request's statements, which [`Planner::start`] begins.
pub struct Capture<'p> {
    log: Option<(&'p Log, Open)>,
}

impl Capture<'_> {
    /// Whether the application's connections opened again for the capture, as the log's do: a request sent before
    /// [`Capture::run`] prepares each statement on them, and the captured one executes them again, as every sample does.
    pub fn reconnected(&self) -> bool {
        self.log.is_some()
    }

    /// Ends the capture with nothing read.
    pub async fn stop(self) -> laravel::Result<()> {
        match self.log {
            Some((log, open)) => log.stop(open).await,
            None => Ok(()),
        }
    }

    /// Runs `work`, and returns its output with the read queries it ran.
    pub async fn run<T>(mut self, work: impl Future<Output = T>) -> laravel::Result<(T, Vec<Statement>)> {
        if let Some((log, open)) = &mut self.log {
            log.skip(open).await?;
        }
        set(Some(Vec::new()));
        let output = work.await;
        let mut statements = set(None).unwrap_or_default();
        if let Some((log, open)) = self.log {
            log.close(open, &mut statements).await?;
        }
        Ok((output, statements))
    }
}

/// What captures the statements of a case's request on an engine, and explains them.
pub struct Planner {
    engine: String,
    /// On MySQL and MariaDB.
    log: Option<Log>,
    /// What is left of the time that the plans which run their statement may take, of the whole run's.
    left: Duration,
}

impl Planner {
    pub fn new(engine: &str, seconds: f64) -> laravel::Result<Self> {
        Ok(Self {
            engine: engine.to_owned(),
            log: match engine {
                "mysql" | "mariadb" => Some(Log::new()?),
                _ => None,
            },
            left: Duration::from_secs_f64(seconds),
        })
    }

    /// Starts a capture of a request's statements.
    pub async fn start(&self) -> laravel::Result<Capture<'_>> {
        Ok(Capture {
            log: match &self.log {
                Some(log) => Some((log, log.open().await?)),
                None => None,
            },
        })
    }

    /// Whether a capture leaves the application's connections closed, as the log's does.
    pub fn reconnects(&self) -> bool {
        self.log.is_some()
    }

    /// The plans of `statements`, the slowest first, each statement once.
    pub async fn explain(&mut self, statements: Vec<Statement>) -> Vec<Plan> {
        let mut slowest: HashMap<String, Statement> = HashMap::new();
        for statement in statements {
            match slowest.entry(statement.sql.clone()) {
                Entry::Occupied(mut kept) if kept.get().ms < statement.ms => {
                    kept.insert(statement);
                }
                Entry::Occupied(_) => {}
                Entry::Vacant(entry) => {
                    entry.insert(statement);
                }
            }
        }
        let mut statements: Vec<Statement> = slowest.into_values().collect();
        statements.sort_by(|a, b| b.ms.total_cmp(&a.ms));

        let mut plans = Vec::with_capacity(statements.len());
        for statement in statements {
            let mut estimated = None;
            let explained = match self.engine.as_str() {
                "postgres" => postgres(&statement).await,
                "sqlite" => sqlite(&statement).await,
                _ => self.logged(&statement, &mut estimated).await,
            };
            let (lines, error) = match explained {
                Ok(lines) => (lines, None),
                Err(error) => (Vec::new(), Some(first_line(&error))),
            };
            plans.push(Plan {
                sql: statement.sql,
                ms: (statement.ms * 10.0).round() / 10.0,
                rows_read: statement.ran.map(|ran| ran.rows_read),
                lines,
                estimated,
                error,
            });
        }
        plans
    }

    /// The plan of `statement` as the log holds it, run while there is time for it, and otherwise `estimated`.
    async fn logged(&mut self, statement: &Statement, estimated: &mut Option<String>) -> laravel::Result<Vec<String>> {
        let (Some(log), Some(ran)) = (&self.log, &statement.ran) else {
            return Err(laravel::Error::msg("the server's slow query log doesn't hold it"));
        };
        if statement.ms < self.left.as_secs_f64() * 1000.0 {
            let started = Instant::now();
            let plan = log.analyze(&ran.text, self.left).await;
            self.left = self.left.saturating_sub(started.elapsed());
            match plan {
                Ok(lines) => return Ok(lines),
                Err(error) => *estimated = Some(first_line(&error)),
            }
        } else {
            *estimated = Some(format!(
                "the run has {:.0} s left for plans that run their statement",
                self.left.as_secs_f64()
            ));
        }
        log.estimate(&ran.text).await
    }
}

fn first_line(error: &laravel::Error) -> String {
    format!("{error:#}").lines().next().unwrap_or_default().to_owned()
}

/// The engine's version, and the settings that decide what it keeps in memory.
pub async fn server(engine: &str) -> laravel::Result<BTreeMap<String, String>> {
    let connection = db::default_connection()?;
    let mut server = BTreeMap::from([("version".to_owned(), connection.server_version().await?)]);
    let settings: &[&str] = match engine {
        "postgres" => &["effective_cache_size", "shared_buffers", "work_mem"],
        "mysql" | "mariadb" => &[
            "innodb_buffer_pool_size",
            "join_buffer_size",
            "sort_buffer_size",
            "tmp_table_size",
        ],
        _ => &[],
    };
    for setting in settings {
        let value = connection
            .query(AssertSqlSafe(match engine {
                "postgres" => format!("select current_setting('{setting}')"),
                _ => format!("select cast(@@global.{setting} as char)"),
            }))
            .scalar::<String>()
            .await?;
        server.insert((*setting).to_owned(), value.unwrap_or_default());
    }
    Ok(server)
}

/// PostgreSQL's generic plan of `statement`, explained with `plan_cache_mode` forcing the generic plan, which reads no
/// value. The statement is prepared with each placeholder typed as the driver binds it: PostgreSQL infers a type from
/// where a placeholder stands, as `varchar` beside a `varchar` column, while the driver binds every string as `text`,
/// which can plan otherwise. So it is prepared once to read the inferred types, then again with each string as `text`.
async fn postgres(statement: &Statement) -> laravel::Result<Vec<String>> {
    let mut tx = db::default_connection()?.begin().await?;
    tx.query("SET LOCAL plan_cache_mode = force_generic_plan")
        .statement()
        .await?;
    let inferred = prepare(&mut tx, &statement.sql, None).await?;
    let types: String = tx
        .query("select array_to_string(parameter_types::text[], ',') from pg_prepared_statements where name = $1")
        .bind(inferred.as_str())
        .select()
        .await?
        .first()
        .map_or(Ok(String::new()), |row| row.try_get(0))?;
    let types: Vec<&str> = types
        .split(',')
        .filter(|kind| !kind.is_empty())
        .map(|kind| match kind {
            "character varying" | "character" => "text",
            kind => kind,
        })
        .collect();
    let name = prepare(&mut tx, &statement.sql, Some(&types)).await?;
    let arguments = match statement.placeholders {
        0 => String::new(),
        count => format!("({})", vec!["NULL"; count].join(", ")),
    };
    let rows = tx
        .query(AssertSqlSafe(format!("EXPLAIN (COSTS OFF) EXECUTE {name}{arguments}")))
        .select()
        .await?;
    for name in [inferred, name] {
        tx.query(AssertSqlSafe(format!("DEALLOCATE {name}")))
            .statement()
            .await?;
    }
    tx.rollback().await?;
    rows.iter().map(|row| row.try_get::<String>(0)).collect()
}

/// Prepares `sql` under a name of its own, with its placeholders of `types`, or of the types PostgreSQL infers. A
/// prepared statement outlives its transaction, so a plan that fails never leaves a name that the next one takes.
async fn prepare(tx: &mut Transaction<'_>, sql: &str, types: Option<&[&str]>) -> laravel::Result<String> {
    let name = format!("bench_plan_{}", PREPARED.fetch_add(1, Ordering::Relaxed));
    let types = match types {
        Some(types) if !types.is_empty() => format!("({})", types.join(", ")),
        _ => String::new(),
    };
    tx.query(AssertSqlSafe(format!("PREPARE {name}{types} AS {sql}")))
        .statement()
        .await?;
    Ok(name)
}

/// SQLite's `EXPLAIN QUERY PLAN` of `statement`, each node indented under its parent, as the shell prints it.
async fn sqlite(statement: &Statement) -> laravel::Result<Vec<String>> {
    let mut query = db::default_connection()?.query(AssertSqlSafe(format!("EXPLAIN QUERY PLAN {}", statement.sql)));
    for _ in 0..statement.placeholders {
        query = query.bind(None::<&str>);
    }
    let mut depths: HashMap<i64, usize> = HashMap::new();
    let mut lines = Vec::new();
    for row in query.select().await? {
        let (id, parent, detail): (i64, i64, String) =
            (row.try_get("id")?, row.try_get("parent")?, row.try_get("detail")?);
        let depth = depths.get(&parent).map_or(0, |depth| depth + 1);
        depths.insert(id, depth);
        lines.push(format!("{}{detail}", "  ".repeat(depth)));
    }
    Ok(lines)
}

/// The indexes that the posts' and the subscribers' searches and pages read on PostgreSQL, by the names that the
/// migrations gave them.
pub struct Indexes {
    full_text: String,
    trigrams: Vec<String>,
}

impl Indexes {
    /// The indexes on `engine`, which only PostgreSQL's checks name.
    pub async fn of(engine: &str) -> laravel::Result<Option<Self>> {
        if engine != "postgres" {
            return Ok(None);
        }
        let mut indexes: Vec<(String, String, String)> = Vec::new();
        let rows = db::default_connection()?
            .query(
                "select tablename, indexname, indexdef from pg_indexes \
                 where schemaname = current_schema() and tablename in ('posts', 'subscribers')",
            )
            .select()
            .await?;
        for row in rows {
            indexes.push((row.try_get(0)?, row.try_get(1)?, row.try_get(2)?));
        }
        let named = |table: &str, definition: &str| -> Vec<String> {
            indexes
                .iter()
                .filter(|(on, _, def)| on == table && def.contains(definition))
                .map(|(_, name, _)| name.clone())
                .collect()
        };
        let one = |table: &str, definition: &str| {
            named(table, definition)
                .into_iter()
                .next()
                .ok_or_else(|| laravel::Error::msg(format!("{table} has no index on `{definition}`")))
        };
        let trigrams = named("subscribers", "gin_trgm_ops");
        if trigrams.len() != 3 {
            return Err(laravel::Error::msg(format!(
                "the subscribers' search has {} trigram indexes, not 3",
                trigrams.len()
            )));
        }
        Ok(Some(Self {
            full_text: one("posts", "(search_vector)")?,
            trigrams,
        }))
    }
}

/// The index of the order that the posts list opens in, and the one of its published posts, on every engine.
const POSTS_ORDER: &str = "posts_publication_id_stage_published_at_id_published_index";
const PUBLISHED_ORDER: &str = "posts_publication_id_published_stage_published_at_id_index";
/// The index that holds the posts' keys with their authors'.
const AUTHORS: &str = "posts_publication_id_user_id_id_index";

/// What a case's plan must show: the plan of the statement that `reads` names and that holds `holds`, with every node
/// of `shows` and none of `lacks`.
struct Expected {
    reads: Reads,
    holds: &'static str,
    shows: Vec<String>,
    lacks: Vec<&'static str>,
}

/// A statement of a list's request, by what it reads of a table.
#[derive(Clone, Copy)]
enum Reads {
    /// The page of records, which selects them by their key first.
    Page(&'static str),
    /// The count of the records that the list matches.
    Count(&'static str),
    /// The keys that each condition of a search finds, which tell how the page then reads them.
    Keys(&'static str),
}

impl Reads {
    fn of(self, sql: &str) -> bool {
        ['"', '`'].iter().any(|quote| match self {
            Self::Page(table) => sql.starts_with(&format!("select {quote}{table}{quote}.{quote}id{quote}")),
            Self::Count(table) => {
                sql.starts_with("select count(*)") && sql.contains(&format!("from {quote}{table}{quote}"))
            }
            Self::Keys(table) => {
                sql.contains("halogen_found_branch") && sql.contains(&format!("from {quote}{table}{quote}"))
            }
        })
    }

    fn name(self) -> &'static str {
        match self {
            Self::Page(_) => "page",
            Self::Count(_) => "count",
            Self::Keys(_) => "keys",
        }
    }
}

/// What the plan of the case `name` must show on `engine` at `rows` rows. The posts list reads its pages in order from
/// an index, with no sort. No index holds an order by the authors' names, so that sort reads every post, from an index
/// that holds all it needs of them. A search that finds its posts through the full-text index alone reads them from the
/// index in its page's statement. One that also finds posts through their author reads the keys that each of its
/// conditions finds in a statement of its own, whose plan starts from the full-text index: an author's posts are a set
/// of keys of their own beside those of the text, never the two indexes' rows read together. The subscribers' page, in
/// their key's order, may walk the key until it holds a page of matches, so their count, which reads them all up to its
/// limit, is the one that must use the trigram indexes, and only once the table is large: PostgreSQL plans a small one
/// by its status's B-tree index.
fn expected(engine: &str, name: &str, rows: u64, indexes: Option<&Indexes>) -> Option<Expected> {
    let scan = |index: &str| format!("Bitmap Index Scan on {index}");
    match (engine, name, indexes) {
        ("postgres", "posts: search" | "posts: search for pho", Some(indexes)) => Some(Expected {
            reads: Reads::Page("posts"),
            holds: "websearch_to_tsquery",
            shows: vec![scan(&indexes.full_text)],
            lacks: vec!["Seq Scan on posts"],
        }),
        ("postgres", "posts: search an author", Some(indexes)) => Some(Expected {
            reads: Reads::Keys("posts"),
            holds: "websearch_to_tsquery",
            shows: vec![scan(&indexes.full_text)],
            lacks: vec!["BitmapOr"],
        }),
        (_, "posts: sort by author", _) => Some(Expected {
            reads: Reads::Page("posts"),
            holds: "halogen_related_key",
            shows: vec![AUTHORS.to_owned()],
            lacks: Vec::new(),
        }),
        (_, "posts: list" | "posts: last page" | "posts: filter", _) => {
            let index = if name == "posts: filter" {
                PUBLISHED_ORDER
            } else {
                POSTS_ORDER
            };
            Some(Expected {
                reads: Reads::Page("posts"),
                holds: "order by",
                shows: vec![match engine {
                    "sqlite" => format!("INDEX {index}"),
                    _ => format!("using {index}"),
                }],
                lacks: vec!["Sort", "Sort:", "filesort", "USE TEMP B-TREE FOR ORDER BY"],
            })
        }
        ("postgres", "subscribers: search", Some(indexes)) if rows >= 100_000 => Some(Expected {
            reads: Reads::Count("subscribers"),
            holds: "ilike",
            shows: std::iter::once("BitmapOr".to_owned())
                .chain(indexes.trigrams.iter().map(|index| scan(index)))
                .collect(),
            lacks: vec!["Seq Scan on subscribers"],
        }),
        ("sqlite", "posts: search" | "posts: search an author" | "posts: search for pho", _) => Some(Expected {
            reads: Reads::Page("posts"),
            holds: "posts_fts",
            shows: vec!["SCAN posts_fts VIRTUAL TABLE INDEX".to_owned()],
            lacks: vec!["SCAN posts"],
        }),
        _ => None,
    }
}

/// Checks the plan of the case `name` on `engine` at `rows` rows against the indexes its search or its order counts
/// on.
pub fn check(engine: &str, name: &str, rows: u64, plans: &[Plan], indexes: Option<&Indexes>) -> Result<(), String> {
    let Some(expected) = expected(engine, name, rows, indexes) else {
        return Ok(());
    };
    let reads = expected.reads.name();
    let Some(plan) = plans
        .iter()
        .find(|plan| expected.reads.of(&plan.sql) && plan.sql.contains(expected.holds))
    else {
        return Err(format!("read no {reads} with {}", expected.holds));
    };
    if let Some(error) = &plan.error {
        return Err(format!("has no plan for its {reads}: {error}"));
    }
    if let Some(node) = expected.shows.iter().find(|node| !shows(&plan.lines, node)) {
        return Err(format!("plans its {reads} without {node}"));
    }
    if let Some(node) = expected.lacks.iter().find(|node| shows(&plan.lines, node)) {
        return Err(format!("plans its {reads} with {node}"));
    }
    Ok(())
}

/// Whether a line of `lines` holds the node `node`, followed by the line's end or by a space, so that `SCAN posts`
/// isn't `SCAN posts_fts`.
fn shows(lines: &[String], node: &str) -> bool {
    lines.iter().any(|line| {
        line.match_indices(node)
            .any(|(at, _)| line[at + node.len()..].chars().next().is_none_or(|next| next == ' '))
    })
}
