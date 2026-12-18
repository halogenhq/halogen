use halogen::i18n::Catalog;
use spatie_health::CheckResult;

/// What the plugin says, from `lang/en.json`, which the Go module's catalog matches key for key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::i18n::Catalog)]
#[catalog(en = include_str!("../lang/en.json"), vi = include_str!("../lang/vi.json"))]
pub(crate) enum HealthText {
    Health,
    #[key("run_checks.label")]
    RunChecks,
    #[key("run_checks.passed")]
    AllPass,
    #[key("run_checks.attention")]
    NeedAttention,
    #[key("run_checks.paused")]
    Paused,
    #[key("run_checks.paused_body")]
    PausedBody,
    #[key("run_checks.failed")]
    Unfinished,
    #[key("run_checks.failed_body")]
    UnfinishedBody,
    #[key("runs.finished")]
    Finished,
    #[key("runs.status")]
    Status,
    #[key("runs.problems")]
    Problems,
    #[key("runs.no_problems")]
    NoProblems,
    #[key("runs.heading")]
    Runs,
    #[key("runs.empty.heading")]
    NoRuns,
    #[key("runs.empty.description")]
    NoRunsDescription,
    #[key("status.passed")]
    Passed,
    #[key("status.warning")]
    Warning,
    #[key("status.failed")]
    Failed,
    #[key("checks.empty.heading")]
    NoResults,
    #[key("checks.empty.description")]
    NoResultsDescription,
    #[key("checks.healthy")]
    Healthy,
    #[key("checks.failing")]
    Failing,
    #[key("checks.skipped")]
    Skipped,
    #[key("summary.no_results")]
    SummaryNoResults,
    #[key("summary.all_pass")]
    SummaryAllPass,
    #[key("summary.attention")]
    SummaryAttention,
    #[key("denied.view")]
    CantView,
    #[key("denied.run")]
    CantRun,
    #[key("check_names.backups")]
    CheckBackups,
    #[key("check_names.cache")]
    CheckCache,
    #[key("check_names.cpu_load")]
    CheckCpuLoad,
    #[key("check_names.database")]
    CheckDatabase,
    #[key("check_names.database_connection_count")]
    CheckDatabaseConnectionCount,
    #[key("check_names.database_size")]
    CheckDatabaseSize,
    #[key("check_names.database_table_size")]
    CheckDatabaseTableSize,
    #[key("check_names.debug_mode")]
    CheckDebugMode,
    #[key("check_names.environment")]
    CheckEnvironment,
    #[key("check_names.flare_error_occurrence_count")]
    CheckFlareErrorOccurrenceCount,
    #[key("check_names.optimized_app")]
    CheckOptimizedApp,
    #[key("check_names.queue")]
    CheckQueue,
    #[key("check_names.redis_memory_usage")]
    CheckRedisMemoryUsage,
    #[key("check_names.schedule")]
    CheckSchedule,
    #[key("check_names.used_disk_space")]
    CheckUsedDiskSpace,
}

impl HealthText {
    /// The words of a check that laravel-health builds in, by the name that it gives the check.
    fn of_check(name: &str) -> Option<Self> {
        Some(match name {
            "Backups" => Self::CheckBackups,
            "Cache" => Self::CheckCache,
            "CpuLoad" => Self::CheckCpuLoad,
            "Database" => Self::CheckDatabase,
            "DatabaseConnectionCount" => Self::CheckDatabaseConnectionCount,
            "DatabaseSize" => Self::CheckDatabaseSize,
            "DatabaseTableSize" => Self::CheckDatabaseTableSize,
            "DebugMode" => Self::CheckDebugMode,
            "Environment" => Self::CheckEnvironment,
            "FlareErrorOccurrenceCount" => Self::CheckFlareErrorOccurrenceCount,
            "OptimizedApp" => Self::CheckOptimizedApp,
            "Queue" => Self::CheckQueue,
            "RedisMemoryUsage" => Self::CheckRedisMemoryUsage,
            "Schedule" => Self::CheckSchedule,
            "UsedDiskSpace" => Self::CheckUsedDiskSpace,
            _ => return None,
        })
    }
}

/// The name that a check's result shows: a built-in check's words in the request's locale, while it keeps
/// the name and the label that laravel-health gives it, or else the label that it registered with.
pub(crate) fn check_label(check: &CheckResult) -> String {
    match HealthText::of_check(&check.name) {
        Some(text) if check.label == default_label(&check.name) => text.message(),
        _ => check.label.clone(),
    }
}

// laravel-health labels a check that sets no label by its name's words, as "Used Disk Space".
fn default_label(name: &str) -> String {
    let mut label = String::new();
    for (index, character) in name.chars().enumerate() {
        if index > 0 && character.is_uppercase() {
            label.push(' ');
        }
        label.push(character);
    }
    label
}
