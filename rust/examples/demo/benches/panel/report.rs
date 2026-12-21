//! The run's numbers: a JSON report that a later run sets itself beside, and the Markdown tables people read.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::plans::Plan;

/// How much a payload grows before the comparison lists it.
const SIZE_TOLERANCE: f64 = 0.05;
/// How much the heap a request takes grows before the comparison lists it, since the allocator's reuse of freed memory
/// makes it vary a little.
const HEAP_TOLERANCE: f64 = 0.25;
/// Below these, a slower median or a larger heap is noise.
const MIN_SLOWER_MS: f64 = 5.0;
const MIN_HEAP_GROWTH_KB: usize = 256;
/// The plans of a case that the Markdown shows, of its slowest queries.
const PLANS_SHOWN: usize = 3;

#[derive(Serialize, Deserialize)]
pub struct Report {
    #[serde(default)]
    pub language: String,
    pub engine: String,
    /// The engine's version, and the settings that decide what it keeps in memory.
    #[serde(default)]
    pub server: BTreeMap<String, String>,
    pub scales: Vec<Scale>,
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
    /// The cases whose plans read without an index that they count on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unindexed: Vec<Unindexed>,
}

#[derive(Serialize, Deserialize)]
pub struct Case {
    pub name: String,
    pub samples: usize,
    pub p50_ms: f64,
    pub p99_ms: f64,
    /// The median request's CPU time.
    #[serde(default)]
    pub cpu_ms: f64,
    /// The median request's queries.
    pub queries: usize,
    /// How often the median request asked the panel's policies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_calls: Option<usize>,
    /// The rows that the server read for the queries of one request, on MySQL and MariaDB.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows_read: Option<u64>,
    /// The response's body, as the panel sends it and gzipped.
    pub bytes: usize,
    pub gzip_bytes: usize,
    /// The median request's peak heap, above what was live before it.
    pub peak_heap_kb: usize,
    /// The median request's allocations, and the bytes that they asked for.
    #[serde(default)]
    pub allocations: usize,
    #[serde(default)]
    pub allocated_kb: usize,
    /// What each row of a longer page allocates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allocations_per_row: Option<usize>,
    /// The rows an export wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<u64>,
    /// The plans of the queries that the case's request read with, the slowest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plans: Vec<Plan>,
}

#[derive(Serialize, Deserialize)]
pub struct Failed {
    pub name: String,
    pub error: String,
}

#[derive(Serialize, Deserialize)]
pub struct Unindexed {
    pub name: String,
    pub plan: String,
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

    /// Where this run costs more than `baseline` on the same engine: more queries or policy calls, a payload more than
    /// 5% larger, a heap more than 25% larger, or a median more than `tolerance` slower.
    pub fn changes(&self, baseline: &Self, tolerance: f64) -> Vec<String> {
        let mut changes = Vec::new();
        if baseline.engine != self.engine {
            return changes;
        }
        for (at, case, was) in self.beside(baseline) {
            if case.queries > was.queries {
                changes.push(format!("{at}: {} queries, up from {}", case.queries, was.queries));
            }
            if let (Some(calls), Some(before)) = (case.policy_calls, was.policy_calls)
                && calls > before
            {
                changes.push(format!("{at}: {calls} policy calls, up from {before}"));
            }
            if grew(case.bytes, was.bytes, SIZE_TOLERANCE) {
                changes.push(format!("{at}: {} bytes, up from {}", case.bytes, was.bytes));
            }
            if case.peak_heap_kb > was.peak_heap_kb + MIN_HEAP_GROWTH_KB
                && grew(case.peak_heap_kb, was.peak_heap_kb, HEAP_TOLERANCE)
            {
                changes.push(format!(
                    "{at}: {} KB of heap, up from {}",
                    case.peak_heap_kb, was.peak_heap_kb
                ));
            }
            if case.p50_ms > was.p50_ms + MIN_SLOWER_MS && case.p50_ms > was.p50_ms * (1.0 + tolerance) {
                changes.push(format!("{at}: p50 {} ms, up from {}", case.p50_ms, was.p50_ms));
            }
        }
        changes
    }

    /// Each case that `baseline` has too, at the same scale, with the words that name it and `baseline`'s numbers.
    fn beside<'a>(&'a self, baseline: &'a Self) -> impl Iterator<Item = (String, &'a Case, &'a Case)> {
        self.scales.iter().flat_map(move |scale| {
            let before = baseline.scales.iter().find(|before| before.rows == scale.rows);
            scale.cases.iter().filter_map(move |case| {
                let was = before?.cases.iter().find(|was| was.name == case.name)?;
                Some((format!("{} rows, {}", thousands(scale.rows), case.name), case, was))
            })
        })
    }

    pub fn markdown(&self) -> String {
        let mut text = String::new();
        let server: Vec<String> = self
            .server
            .iter()
            .map(|(name, value)| format!("{name} {value}"))
            .collect();
        for scale in &self.scales {
            let _ = writeln!(
                text,
                "### {} at {} rows\n\nSubscribers, posts and comments, {} each, seeded in {:.0} s. Server: {}.\n",
                engine_name(&self.engine),
                thousands(scale.rows),
                thousands(scale.rows),
                scale.seed_seconds,
                server.join(", "),
            );
            text.push_str(
                "| Case | Samples | p50 | p99 | CPU | Queries | Policy calls | Rows read | Payload | gzip | Peak heap \
                 | Allocations | Slowest query |\n",
            );
            text.push_str("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|\n");
            for case in &scale.cases {
                let rows = case
                    .rows
                    .map(|rows| format!(" ({} rows)", thousands(rows)))
                    .unwrap_or_default();
                let per_row = case
                    .allocations_per_row
                    .map(|allocations| format!(", {} a row", thousands(allocations as u64)))
                    .unwrap_or_default();
                let _ = writeln!(
                    text,
                    "| {}{rows} | {} | {:.1} ms | {:.1} ms | {:.1} ms | {} | {} | {} | {} | {} | {} \
                     | {} ({}){per_row} | {} |",
                    case.name,
                    case.samples,
                    case.p50_ms,
                    case.p99_ms,
                    case.cpu_ms,
                    case.queries,
                    case.policy_calls.map(|calls| calls.to_string()).unwrap_or_default(),
                    case.rows_read.map(thousands).unwrap_or_default(),
                    kilobytes(case.bytes),
                    kilobytes(case.gzip_bytes),
                    kilobytes(case.peak_heap_kb * 1024),
                    thousands(case.allocations as u64),
                    kilobytes(case.allocated_kb * 1024),
                    case.plans.first().map(slowest).unwrap_or_default(),
                );
            }
            for failed in &scale.failed {
                let _ = writeln!(text, "\nFailed: {}, which {}.", failed.name, failed.error);
            }
            for unindexed in &scale.unindexed {
                let _ = writeln!(
                    text,
                    "\nWithout its index: {}, which {}.",
                    unindexed.name, unindexed.plan
                );
            }
            text.push('\n');
            plans(&mut text, scale);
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
            let rows_read = plan
                .rows_read
                .map(|rows| format!(", {} rows read", thousands(rows)))
                .unwrap_or_default();
            let _ = writeln!(text, "{:.1} ms{rows_read}\n\n```sql\n{}\n```\n", plan.ms, plan.sql);
            if let Some(reason) = &plan.estimated {
                let _ = writeln!(text, "Estimated: {reason}\n");
            }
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

/// A query's time, and how its plan reads its first two tables or indexes.
fn slowest(plan: &Plan) -> String {
    let mut reads: Vec<&str> = Vec::new();
    for line in &plan.lines {
        let node = line.trim_start().trim_start_matches("->").trim_start();
        // What an engine says of a node, after its name.
        let node = node.split("  (").next().unwrap_or(node);
        let is_read = node.contains(" on ") || node.starts_with("SCAN ") || node.starts_with("SEARCH ");
        if is_read && !node.contains(": ") && !reads.contains(&node) {
            reads.push(node);
        }
    }
    reads.truncate(2);
    format!("{:.1} ms {}", plan.ms, reads.join(", "))
        .trim_end()
        .replace('|', "\\|")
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
