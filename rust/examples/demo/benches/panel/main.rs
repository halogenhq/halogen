//! The panel's benchmark: The Forge grown to a scale, and the visits and writes its staff make most, measured through
//! the demo's whole stack (routing, middleware, policies, Halogen and the database) in the release profile, without a
//! socket.
//!
//! ```sh
//! DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 cargo bench -p halogen-demo --bench panel
//! ```
//!
//! The bench empties the database `DATABASE_URL` names with `migrate:fresh --seed`, so the name must contain `bench`.
//! It then grows the subscribers, the posts and the comments to each scale of `BENCH_ROWS` in turn, and at each
//! measures the cases of `cases.rs`: each request's latency (p50 and p99), its queries, its payload and the heap it
//! takes, with the plans of its queries on PostgreSQL and SQLite (`plans.rs`), and fails a case whose page or count
//! plans without an index it counts on. It also measures the initial JavaScript of each page of the renderer's
//! embedded bundle. Build it with the engine's feature, as `--no-default-features --features mysql` for MySQL and
//! MariaDB.
//!
//! | Variable | Default | |
//! |---|---|---|
//! | `BENCH_ROWS` | `10000` | The scales, in rows of each table |
//! | `BENCH_SAMPLES` | `30` | The most samples of a case |
//! | `BENCH_MIN_SAMPLES` | `5` | The fewest samples of a case, which `BENCH_CASE_SECONDS` can't cut |
//! | `BENCH_CASE_SECONDS` | `10` | How long a case samples for, past its fewest samples |
//! | `BENCH_REUSE` | | `1` keeps the database that a run with the same `APP_KEY` left, not `migrate:fresh --seed` |
//! | `BENCH_OUT` | `target/bench/<engine>.json` | The JSON report |
//! | `BENCH_BASELINE` | | An earlier run's JSON report on the same engine: the run fails where it regressed |
//! | `BENCH_TOLERANCE` | `0.3` | How much slower a case's median may be than the baseline's |
//!
//! The tables go to stdout, and to the job's summary on GitHub Actions.

mod bundle;
mod cases;
mod heap;
mod plans;
mod report;
mod seed;

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use halogen_react::React;
use laravel::testing::prelude::*;

use crate::report::Report;

#[global_allocator]
static HEAP: heap::Counting<mimalloc::MiMalloc> = heap::Counting::new(mimalloc::MiMalloc);

/// The queries the application ran since a sample started.
static QUERIES: AtomicUsize = AtomicUsize::new(0);

pub struct Settings {
    database_url: String,
    engine: String,
    rows: Vec<u64>,
    max_samples: usize,
    min_samples: usize,
    case_seconds: f64,
    is_fresh: bool,
    out: PathBuf,
    baseline: Option<PathBuf>,
    tolerance: f64,
}

fn main() -> ExitCode {
    // `cargo test --benches` runs this target without `--bench`: it has nothing to test.
    if !env::args().any(|argument| argument == "--bench") {
        return ExitCode::SUCCESS;
    }
    let result = Settings::from_env().and_then(|settings| {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(run(settings))
    });
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::FAILURE
        }
    }
}

/// Runs the bench, and returns whether every case ran and held against the baseline.
async fn run(settings: Settings) -> laravel::Result<bool> {
    let app = app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            // The magazine's name, which `.env.example` gives the panel's brand.
            ("APP_NAME", "The Forge"),
            ("APP_ENV", "production"),
            ("APP_DEBUG", "false"),
            ("APP_URL", "http://localhost"),
            ("DATABASE_URL", settings.database_url.as_str()),
            ("LOG_LEVEL", "error"),
            ("QUEUE_CONNECTION", "sync"),
        ])
        .create();
    app.scope(async || {
        laravel::db::listen(|query| {
            QUERIES.fetch_add(1, Ordering::Relaxed);
            plans::record(query);
        });
        if settings.is_fresh {
            app.command("migrate:fresh --seed --force").await.assert_successful();
        }

        let mut scales = Vec::new();
        for &rows in &settings.rows {
            let started = Instant::now();
            seed::grow(rows, &settings.engine).await?;
            let seed_seconds = started.elapsed().as_secs_f64();
            eprintln!("Seeded {rows} rows in {seed_seconds:.0} s, measuring…");
            scales.push(cases::run(&app, &settings, rows, seed_seconds).await?);
        }
        let report = Report {
            engine: settings.engine.clone(),
            scales,
            bundle: bundle::pages::<React>()?,
        };

        report.write(&settings.out)?;
        let mut markdown = report.markdown();
        let regressions = match &settings.baseline {
            Some(baseline) => report.regressions(&Report::read(baseline)?, settings.tolerance),
            None => Vec::new(),
        };
        if !regressions.is_empty() {
            markdown.push_str("\n### Regressions against the baseline\n\n");
            for regression in &regressions {
                markdown.push_str(&format!("- {regression}\n"));
            }
        }
        println!("{markdown}");
        if let Ok(summary) = env::var("GITHUB_STEP_SUMMARY") {
            use std::io::Write;
            std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(summary)?
                .write_all(markdown.as_bytes())?;
        }
        eprintln!("Wrote {}", settings.out.display());
        Ok(report.is_complete() && regressions.is_empty())
    })
    .await
}

impl Settings {
    fn from_env() -> laravel::Result<Self> {
        let database_url = env::var("DATABASE_URL").unwrap_or_default();
        let name = database_url
            .split(['?', '#'])
            .next()
            .and_then(|url| url.rsplit('/').next())
            .unwrap_or_default();
        if !name.contains("bench") {
            return Err(laravel::Error::msg(
                "Set DATABASE_URL to a database created for the bench, whose name contains `bench`, such as \
                 postgres://127.0.0.1/halogen_bench: the bench empties it.",
            ));
        }
        let engine = match database_url.split(':').next().unwrap_or_default() {
            "postgres" | "postgresql" => "postgres",
            "mysql" => "mysql",
            "mariadb" => "mariadb",
            "sqlite" => "sqlite",
            scheme => {
                return Err(laravel::Error::msg(format!(
                    "the bench doesn't know the engine `{scheme}`"
                )));
            }
        };
        let mut rows = number_list(&variable("BENCH_ROWS").unwrap_or_else(|| "10000".to_owned()))?;
        rows.sort_unstable();
        rows.dedup();
        let out = variable("BENCH_OUT").map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../target/bench/{engine}.json")),
            PathBuf::from,
        );
        Ok(Self {
            engine: engine.to_owned(),
            database_url,
            rows,
            max_samples: number("BENCH_SAMPLES", 30)?,
            min_samples: number("BENCH_MIN_SAMPLES", 5)?,
            case_seconds: number("BENCH_CASE_SECONDS", 10.0)?,
            is_fresh: variable("BENCH_REUSE").as_deref() != Some("1"),
            out,
            baseline: variable("BENCH_BASELINE").map(PathBuf::from),
            tolerance: number("BENCH_TOLERANCE", 0.3)?,
        })
    }
}

fn variable(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

fn number<T: std::str::FromStr>(name: &str, default: T) -> laravel::Result<T> {
    variable(name).map_or(Ok(default), |value| {
        value
            .replace('_', "")
            .parse()
            .map_err(|_| laravel::Error::msg(format!("{name} isn't a number: {value}")))
    })
}

fn number_list(list: &str) -> laravel::Result<Vec<u64>> {
    list.split(',')
        .map(|rows| {
            rows.trim()
                .replace('_', "")
                .parse()
                .map_err(|_| laravel::Error::msg(format!("BENCH_ROWS isn't a list of numbers: {list}")))
        })
        .collect()
}
