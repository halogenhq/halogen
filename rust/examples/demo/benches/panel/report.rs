//! The run's numbers: a JSON report that a later run compares itself with, and the Markdown tables people read.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::bundle::Page;
use crate::plans::Plan;

/// How much a measure that doesn't depend on the machine may grow before the run fails: the payload, the bundle.
const SIZE_TOLERANCE: f64 = 0.05;
/// How much the heap a request takes may grow, which the allocator's reuse of freed memory makes vary a little.
const HEAP_TOLERANCE: f64 = 0.25;
/// Below these, a slower median or a larger heap is noise.
const MIN_SLOWER_MS: f64 = 5.0;
const MIN_HEAP_GROWTH_KB: usize = 256;
/// The plans of a case that the Markdown shows, of its slowest queries.
const PLANS_SHOWN: usize = 3;

#[derive(Serialize, Deserialize)]
pub struct Report {
    pub engine: String,
    pub scales: Vec<Scale>,
    pub bundle: Vec<Page>,
}

#[derive(Serialize, Deserialize)]
pub struct Scale {
    /// The subscribers, posts and comments, each.
    pub rows: u64,
    pub seed_seconds: f64,
    pub cases: Vec<Case>,
    /// The cases whose requests failed, which fail the run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed: Vec<Failed>,
}

#[derive(Serialize, Deserialize)]
pub struct Case {
    pub name: String,
    pub samples: usize,
    pub p50_ms: f64,
    pub p99_ms: f64,
    /// The median request's queries.
    pub queries: usize,
    /// The response's body, as the panel sends it and gzipped.
    pub bytes: usize,
    pub gzip_bytes: usize,
    /// The median request's peak heap, above what was live before it.
    pub peak_heap_kb: usize,
    /// The rows an export wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<u64>,
    /// The plans of the queries that the case's request read with, the slowest first, on the engines that explain a
    /// statement without its values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plans: Vec<Plan>,
}

#[derive(Serialize, Deserialize)]
pub struct Failed {
    pub name: String,
    pub error: String,
}

impl Report {
    /// Whether every case of every scale ran.
    pub fn is_complete(&self) -> bool {
        self.scales.iter().all(|scale| scale.failed.is_empty())
    }

    pub fn read(path: &Path) -> laravel::Result<Self> {
        Ok(serde_json::from_str(&fs::read_to_string(path)?)?)
    }

    pub fn write(&self, path: &Path) -> laravel::Result<()> {
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    /// Where this run is worse than `baseline` on the same engine: more queries, a payload or a bundle more than 5%
    /// larger, a heap more than 25% larger, or a median more than `tolerance` slower.
    pub fn regressions(&self, baseline: &Self, tolerance: f64) -> Vec<String> {
        let mut regressions = Vec::new();
        if baseline.engine != self.engine {
            return regressions;
        }
        for scale in &self.scales {
            let Some(before) = baseline.scales.iter().find(|before| before.rows == scale.rows) else {
                continue;
            };
            for case in &scale.cases {
                let Some(was) = before.cases.iter().find(|was| was.name == case.name) else {
                    continue;
                };
                let at = format!("{} rows, {}", thousands(scale.rows), case.name);
                if case.queries > was.queries {
                    regressions.push(format!("{at}: {} queries, up from {}", case.queries, was.queries));
                }
                if grew(case.bytes, was.bytes, SIZE_TOLERANCE) {
                    regressions.push(format!("{at}: {} bytes, up from {}", case.bytes, was.bytes));
                }
                if case.peak_heap_kb > was.peak_heap_kb + MIN_HEAP_GROWTH_KB
                    && grew(case.peak_heap_kb, was.peak_heap_kb, HEAP_TOLERANCE)
                {
                    regressions.push(format!(
                        "{at}: {} KB of heap, up from {}",
                        case.peak_heap_kb, was.peak_heap_kb
                    ));
                }
                if case.p50_ms > was.p50_ms + MIN_SLOWER_MS && case.p50_ms > was.p50_ms * (1.0 + tolerance) {
                    regressions.push(format!("{at}: p50 {} ms, up from {}", case.p50_ms, was.p50_ms));
                }
            }
        }
        for page in &self.bundle {
            if let Some(was) = baseline.bundle.iter().find(|was| was.page == page.page)
                && grew(page.gzip_bytes, was.gzip_bytes, SIZE_TOLERANCE)
            {
                regressions.push(format!(
                    "bundle, {}: {} gzip bytes, up from {}",
                    page.page, page.gzip_bytes, was.gzip_bytes
                ));
            }
        }
        regressions
    }

    pub fn markdown(&self) -> String {
        let mut text = String::new();
        for scale in &self.scales {
            let _ = writeln!(
                text,
                "### {} at {} rows\n\nSubscribers, posts and comments, {} each, seeded in {:.0} s.\n",
                engine_name(&self.engine),
                thousands(scale.rows),
                thousands(scale.rows),
                scale.seed_seconds,
            );
            text.push_str("| Case | Samples | p50 | p99 | Queries | Payload | gzip | Peak heap |\n");
            text.push_str("|---|--:|--:|--:|--:|--:|--:|--:|\n");
            for case in &scale.cases {
                let rows = case
                    .rows
                    .map(|rows| format!(" ({} rows)", thousands(rows)))
                    .unwrap_or_default();
                let _ = writeln!(
                    text,
                    "| {}{rows} | {} | {:.1} ms | {:.1} ms | {} | {} | {} | {} |",
                    case.name,
                    case.samples,
                    case.p50_ms,
                    case.p99_ms,
                    case.queries,
                    kilobytes(case.bytes),
                    kilobytes(case.gzip_bytes),
                    kilobytes(case.peak_heap_kb * 1024),
                );
            }
            for failed in &scale.failed {
                let _ = writeln!(text, "\nFailed: {}, which {}.", failed.name, failed.error);
            }
            text.push('\n');
            plans(&mut text, scale);
        }
        text.push_str("### Initial JavaScript per page\n\n| Page | Files | Size | gzip |\n|---|--:|--:|--:|\n");
        for page in &self.bundle {
            let _ = writeln!(
                text,
                "| {} | {} | {} | {} |",
                page.page,
                page.files,
                kilobytes(page.bytes),
                kilobytes(page.gzip_bytes)
            );
        }
        text
    }
}

/// The plans of each case's slowest queries at a scale, in a block that the summary shows folded: the JSON report
/// keeps every query's.
fn plans(text: &mut String, scale: &Scale) {
    if scale.cases.iter().all(|case| case.plans.is_empty()) {
        return;
    }
    let _ = writeln!(
        text,
        "<details><summary>The plans of each case's {PLANS_SHOWN} slowest queries at {} rows</summary>\n",
        thousands(scale.rows)
    );
    for case in scale.cases.iter().filter(|case| !case.plans.is_empty()) {
        let _ = writeln!(text, "#### {}\n", case.name);
        for plan in case.plans.iter().take(PLANS_SHOWN) {
            let _ = writeln!(text, "{:.1} ms\n\n```sql\n{}\n```\n", plan.ms, plan.sql);
            match &plan.error {
                Some(error) => {
                    let _ = writeln!(text, "No plan: {error}\n");
                }
                None => {
                    let _ = writeln!(text, "```text\n{}\n```\n", plan.lines.join("\n"));
                }
            }
        }
    }
    text.push_str("</details>\n\n");
}

fn grew(now: usize, was: usize, tolerance: f64) -> bool {
    now as f64 > was as f64 * (1.0 + tolerance)
}

pub fn engine_name(engine: &str) -> &str {
    match engine {
        "postgres" => "PostgreSQL",
        "mysql" => "MySQL",
        "mariadb" => "MariaDB",
        "sqlite" => "SQLite",
        other => other,
    }
}

fn kilobytes(bytes: usize) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}

pub fn thousands(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}
