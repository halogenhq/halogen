//! The statements that MySQL and MariaDB ran for a case's request, and their plans. Neither server explains a statement
//! without its values, which a query listener never sees, so both come from the server's slow query log: while the
//! request runs, the log is written to `mysql.slow_log` and takes every statement, with its values and the rows it
//! read. Setting it needs a user that may `SET GLOBAL`, and the server's own settings come back after each request.

use std::time::Duration;

use laravel::db::{self, AssertSqlSafe, Connection, Driver, Transaction};
use serde_json::Value;
use tokio::time::{Instant, sleep};

use crate::plans::Statement;

/// How long a request's statements may take to reach the log, which a server writes after it sends their rows.
const LOG_DELAY: Duration = Duration::from_secs(1);

pub struct Log {
    /// A connection of the bench's own, which the log leaves out: it opened before the log did.
    server: Connection,
}

/// The log while a request runs.
pub struct Open {
    /// The statement that puts the server's settings back.
    restore: String,
    /// The server's time when the log opened.
    since: String,
}

/// A statement as the server ran it.
pub struct Ran {
    pub text: String,
    pub rows_read: u64,
}

impl Log {
    pub fn new() -> laravel::Result<Self> {
        let databases = db::manager();
        let mut config = databases.configuration(&databases.default_connection_name())?;
        config.max_connections = 1;
        Ok(Self {
            server: databases.connect(config)?,
        })
    }

    /// Opens the log, and the application's connections again: a server decides whether the log gets a statement's
    /// values when the statement is prepared, and a session keeps the settings it started with.
    pub async fn open(&self) -> laravel::Result<Open> {
        let (filter, unfiltered) = if self.is_mariadb() {
            (
                ", ', log_slow_filter = ''', @@global.log_slow_filter, ''''",
                ", log_slow_filter = ''",
            )
        } else {
            ("", "")
        };
        let restore = self
            .text(&format!(
                "select concat('SET GLOBAL slow_query_log = ', @@global.slow_query_log, ', long_query_time = ', \
                 @@global.long_query_time, ', log_output = ''', @@global.log_output, ''''{filter})"
            ))
            .await?;
        self.set(&format!(
            "SET GLOBAL log_output = 'TABLE', long_query_time = 0{unfiltered}, slow_query_log = 1"
        ))
        .await?;
        let since = self.text("select cast(current_timestamp(6) as char)").await?;
        db::default_connection()?.disconnect();
        Ok(Open { restore, since })
    }

    /// Leaves what ran before now out of what the log gives.
    pub async fn skip(&self, open: &mut Open) -> laravel::Result<()> {
        open.since = self.text("select cast(current_timestamp(6) as char)").await?;
        Ok(())
    }

    /// Gives each of `statements` what the log says of it, and closes the log.
    pub async fn close(&self, log: Open, statements: &mut [Statement]) -> laravel::Result<()> {
        let read = self.read(&log.since, statements).await;
        self.stop(log).await?;
        read
    }

    /// Closes the log: the server's settings come back, and the application's connections open again with them.
    pub async fn stop(&self, log: Open) -> laravel::Result<()> {
        self.set(&log.restore).await?;
        db::default_connection()?.disconnect();
        Ok(())
    }

    async fn read(&self, since: &str, statements: &mut [Statement]) -> laravel::Result<()> {
        let started = Instant::now();
        loop {
            let logged = self
                .server
                .query(
                    "select convert(sql_text using utf8mb4), cast(rows_examined as unsigned) from mysql.slow_log \
                     where db = database() and start_time >= cast(? as datetime(6)) order by start_time",
                )
                .bind(since)
                .select_as::<(String, u64)>()
                .await?;
            let mut logged: Vec<Ran> = logged
                .into_iter()
                .map(|(text, rows_read)| Ran { text, rows_read })
                .collect();
            for statement in &mut *statements {
                let at = logged.iter().position(|ran| fills(&statement.sql, &ran.text));
                statement.ran = at.map(|at| logged.remove(at));
            }
            if statements.iter().all(|statement| statement.ran.is_some()) || started.elapsed() > LOG_DELAY {
                return Ok(());
            }
            sleep(Duration::from_millis(50)).await;
        }
    }

    /// Runs the statement `text` under the server's `EXPLAIN ANALYZE`, which the server stops at `limit`, and returns
    /// its plan with what each node read.
    pub async fn analyze(&self, text: &str, limit: Duration) -> laravel::Result<Vec<String>> {
        let mut session = self.server.begin().await?;
        let plan = if self.is_mariadb() {
            set(
                &mut session,
                &format!("SET SESSION max_statement_time = {:.3}", limit.as_secs_f64()),
            )
            .await?;
            let plan = explain(&mut session, "ANALYZE FORMAT=JSON", text).await;
            set(&mut session, "SET SESSION max_statement_time = 0").await?;
            outline(&plan?)?
        } else {
            set(
                &mut session,
                &format!("SET SESSION max_execution_time = {}", limit.as_millis().max(1)),
            )
            .await?;
            let before = pool_reads(&mut session).await?;
            let plan = explain(&mut session, "EXPLAIN ANALYZE", text).await;
            set(&mut session, "SET SESSION max_execution_time = 0").await?;
            let mut lines: Vec<String> = plan?.lines().map(str::to_owned).collect();
            // MariaDB's plan counts the pages that each table read; MySQL's counts none.
            let read = pool_reads(&mut session).await?.saturating_sub(before);
            lines.push(format!("Innodb_buffer_pool_reads grew by {read}"));
            lines
        };
        session.rollback().await?;
        Ok(plan)
    }

    /// The plan that the server makes for the statement `text` without running it.
    pub async fn estimate(&self, text: &str) -> laravel::Result<Vec<String>> {
        let mut session = self.server.begin().await?;
        let plan = if self.is_mariadb() {
            outline(&explain(&mut session, "EXPLAIN FORMAT=JSON", text).await?)?
        } else {
            let plan = explain(&mut session, "EXPLAIN FORMAT=TREE", text).await?;
            plan.lines().map(str::to_owned).collect()
        };
        session.rollback().await?;
        Ok(plan)
    }

    fn is_mariadb(&self) -> bool {
        self.server.driver() == Driver::MariaDb
    }

    async fn text(&self, sql: &str) -> laravel::Result<String> {
        self.server
            .query(AssertSqlSafe(sql.to_owned()))
            .scalar::<String>()
            .await?
            .ok_or_else(|| laravel::Error::msg(format!("the server answered no row to {sql}")))
    }

    async fn set(&self, sql: &str) -> laravel::Result<()> {
        self.server.query(AssertSqlSafe(sql.to_owned())).unprepared().await?;
        Ok(())
    }
}

async fn set(session: &mut Transaction<'_>, sql: &str) -> laravel::Result<()> {
    session.query(AssertSqlSafe(sql.to_owned())).unprepared().await?;
    Ok(())
}

async fn explain(session: &mut Transaction<'_>, explain: &str, text: &str) -> laravel::Result<String> {
    session
        .query(AssertSqlSafe(format!("{explain} {text}")))
        .scalar::<String>()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("{explain} answered no row")))
}

/// The reads that InnoDB's buffer pool didn't hold, over the server's life.
async fn pool_reads(session: &mut Transaction<'_>) -> laravel::Result<u64> {
    let reads = session
        .query(
            "select cast(variable_value as unsigned) from performance_schema.global_status \
             where variable_name = 'Innodb_buffer_pool_reads'",
        )
        .scalar::<u64>()
        .await?;
    Ok(reads.unwrap_or_default())
}

/// Whether `text` is the statement `sql` with a value in each placeholder's place.
fn fills(sql: &str, text: &str) -> bool {
    let mut pieces = sql.trim().split('?');
    let Some(mut rest) = pieces.next().and_then(|first| text.trim().strip_prefix(first)) else {
        return false;
    };
    let mut pieces = pieces.peekable();
    while let Some(piece) = pieces.next() {
        if pieces.peek().is_none() {
            return rest.ends_with(piece);
        }
        let Some(at) = rest.find(piece) else {
            return false;
        };
        rest = &rest[at + piece.len()..];
    }
    rest.is_empty()
}

/// MariaDB's plan, which is JSON alone once it says what it read, as a node per line like the other engines' plans.
fn outline(plan: &str) -> laravel::Result<Vec<String>> {
    let plan: Value = serde_json::from_str(plan)?;
    let mut lines = Vec::new();
    for (name, node) in fields(&plan) {
        nodes(name, node, 0, &mut lines);
    }
    Ok(lines)
}

fn nodes(name: &str, node: &Value, depth: usize, lines: &mut Vec<String>) {
    let (children, attributes): (Vec<_>, Vec<_>) = fields(node).partition(|(_, value)| holds_fields(value));
    let label = match (node["access_type"].as_str(), node["table_name"].as_str()) {
        (Some(access), Some(table)) => match node["key"].as_str() {
            Some(key) => format!("{access} on {table} using {key}"),
            None => format!("{access} on {table}"),
        },
        _ => name.to_owned(),
    };
    let attributes: Vec<String> = attributes
        .into_iter()
        .filter(|(name, _)| !matches!(*name, "access_type" | "table_name" | "key"))
        .map(|(name, value)| match value.as_str() {
            Some(text) => format!("{name}={text}"),
            None => format!("{name}={value}"),
        })
        .collect();
    let indent = "  ".repeat(depth);
    lines.push(if attributes.is_empty() {
        format!("{indent}{label}")
    } else {
        format!("{indent}{label}  ({})", attributes.join(" "))
    });
    for (name, child) in children {
        nodes(name, child, depth + 1, lines);
    }
}

/// The fields of an object, or of every object of a list, such as the tables of a `nested_loop`.
fn fields(node: &Value) -> impl Iterator<Item = (&str, &Value)> {
    let objects = match node {
        Value::Array(items) => items.as_slice(),
        node => std::slice::from_ref(node),
    };
    objects
        .iter()
        .filter_map(Value::as_object)
        .flatten()
        .map(|(name, value)| (name.as_str(), value))
}

fn holds_fields(value: &Value) -> bool {
    value.is_object() || value.as_array().is_some_and(|items| items.iter().any(Value::is_object))
}
