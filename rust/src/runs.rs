use halogen::HasOptions;
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Color, PageTable};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use spatie_health::integration::{HealthFactory, blocking};
use spatie_health::stores::{HealthHistory, HistoryModel};
use spatie_health::{CheckResult, Snapshot, Status};

use crate::HealthUser;
use crate::text::{HealthText, check_label};

/// How a run ended, which is how its worst check did.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    laravel::Enum,
    HasOptions,
    halogen::HasLabel,
)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RunStatus {
    #[label(HealthText::Passed)]
    Passed,
    #[label(HealthText::Warning)]
    Warning,
    #[label(HealthText::Failed)]
    Failed,
}

impl RunStatus {
    fn of(status: Status) -> Self {
        match status {
            Status::Ok | Status::Skipped => Self::Passed,
            Status::Warning => Self::Warning,
            Status::Failed | Status::Crashed => Self::Failed,
        }
    }
}

/// A run of the checks, as the history keeps it.
#[derive(halogen::Row, Serialize, Clone)]
pub(crate) struct HealthRun {
    #[row(key)]
    id: i64,
    finished_at: Timestamp,
    status: RunStatus,
    /// The names of the checks that warned or failed, or none when every check passed.
    problems: Option<String>,
}

impl HealthRun {
    fn new(id: i64, snapshot: &Snapshot) -> laravel::Result<Self> {
        let labels: Vec<_> = problems(snapshot).map(check_label).collect();
        Ok(Self {
            id,
            finished_at: Timestamp::from_second(i64::try_from(snapshot.finished_at)?)?,
            status: worst(snapshot),
            problems: (!labels.is_empty()).then(|| labels.join(", ")),
        })
    }
}

/// The runs of `health_history`, the table of the crate's database store, newest first. An application
/// that keeps its results elsewhere has none here.
pub(crate) struct HealthRuns;

impl HealthRuns {
    pub(crate) fn table<U: HealthUser>() -> PageTable<U> {
        let table = Table::new()
            .heading(HealthText::Runs)
            .columns((
                TextColumn::new(HealthRun::finished_at)
                    .label(HealthText::Finished)
                    .date_time()
                    .since_tooltip(),
                TextColumn::new(HealthRun::status)
                    .label(HealthText::Status)
                    .badge()
                    .labels(RunStatus::options())
                    .colors([
                        (RunStatus::Passed, Color::Success),
                        (RunStatus::Warning, Color::Warning),
                        (RunStatus::Failed, Color::Danger),
                    ]),
                TextColumn::new(HealthRun::problems)
                    .label(HealthText::Problems)
                    .placeholder(HealthText::NoProblems),
            ))
            .default_sort(HealthRun::id, SortDirection::Desc)
            .empty_state_heading(HealthText::NoRuns)
            .empty_state_description(HealthText::NoRunsDescription)
            .paginated([10, 25, 50]);
        PageTable::source(Self, table)
    }
}

impl<U: HealthUser> TableSource<U> for HealthRuns {
    type Row = HealthRun;

    const SORTABLE: &'static [&'static str] = &["id"];

    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<HealthRun>> {
        let total = HealthHistory::query().count().await?;
        let runs = HealthHistory::query()
            .order_by(match query.sort.first() {
                Some((_, SortDirection::Asc)) => HealthHistory::id.asc(),
                _ => HealthHistory::id.desc(),
            })
            .offset(query.offset())
            .limit(query.per_page)
            .get()
            .await?;
        let rows = runs
            .iter()
            .map(|run| HealthRun::new(run.id, &run.snapshot()?))
            .collect::<laravel::Result<_>>()?;
        Ok(SourcePage {
            rows,
            total: Some(total),
        })
    }
}

/// The last results, from the first store that the application configures, or none before the first run.
pub(crate) async fn latest() -> laravel::Result<Option<Snapshot>> {
    let factory = HealthFactory::clone(&*laravel::resolve::<HealthFactory>().await?);
    blocking(move || (factory.0)()?.latest()).await
}

fn worst(snapshot: &Snapshot) -> RunStatus {
    snapshot
        .check_results
        .iter()
        .map(|check| RunStatus::of(check.status))
        .max()
        .unwrap_or(RunStatus::Passed)
}

pub(crate) fn problems(snapshot: &Snapshot) -> impl Iterator<Item = &CheckResult> {
    snapshot
        .check_results
        .iter()
        .filter(|check| RunStatus::of(check.status) != RunStatus::Passed)
}
