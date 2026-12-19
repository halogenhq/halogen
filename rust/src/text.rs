use halogen::i18n::Catalog;
use spatie_health::{CheckResult, Status};

/// What the plugin says, from `lang/en.json`, which the Go module's catalog matches key for key. An application
/// rewords it, or gives it another locale, with the panel's `catalog_translations::<HealthText>(locale, json)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::i18n::Catalog)]
#[catalog(en = include_str!("../lang/en.json"), vi = include_str!("../lang/vi.json"))]
pub enum HealthText {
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
    #[key("checks.unfinished")]
    NotFinished,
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
    #[key("check_summaries.debug_mode.on")]
    On,
    #[key("check_summaries.debug_mode.off")]
    Off,
    #[key("check_summaries.connections")]
    Connections,
    #[key("check_summaries.errors")]
    Errors,
    #[key("check_summaries.memory")]
    MemoryUsed,
    #[key("check_messages.backups.none")]
    NoBackups,
    #[key("check_messages.backups.too_few")]
    TooFewBackups,
    #[key("check_messages.backups.too_many")]
    TooManyBackups,
    #[key("check_messages.backups.too_old")]
    NewestBackupTooOld,
    #[key("check_messages.backups.too_recent")]
    OldestBackupTooRecent,
    #[key("check_messages.backups.too_small")]
    BackupsTooSmall,
    #[key("check_messages.cache.store")]
    CacheStoreUnavailable,
    #[key("check_messages.cache.value")]
    CacheUnusable,
    #[key("check_messages.cpu_load")]
    CpuLoadHigh,
    #[key("check_messages.database")]
    DatabaseUnreachable,
    #[key("check_messages.database_connection_count")]
    TooManyConnections,
    #[key("check_messages.database_size")]
    DatabaseTooLarge,
    #[key("check_messages.database_table_size")]
    TablesTooLarge,
    #[key("check_messages.debug_mode.on")]
    DebugModeOn,
    #[key("check_messages.debug_mode.off")]
    DebugModeOff,
    #[key("check_messages.environment")]
    WrongEnvironment,
    #[key("check_messages.flare_error_occurrence_count")]
    TooManyErrors,
    #[key("check_messages.optimized_app")]
    OptimizationUnverified,
    #[key("check_messages.queue")]
    QueueStalled,
    #[key("check_messages.redis_memory_usage")]
    RedisMemory,
    #[key("check_messages.schedule")]
    ScheduleStalled,
    #[key("check_messages.used_disk_space")]
    DiskAlmostFull,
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

/// The value of a check's card: what the check measured, such as 3 ms, in the plugin's words for a check that
/// laravel-health builds in, or else its status in words, as Healthy rather than the check's "ok".
pub(crate) fn check_summary(check: &CheckResult) -> String {
    let summary = check.short_summary.as_str();
    // A run writes the status, as "ok", in place of a summary that a check left empty, and its own words for a
    // check that crashed.
    if summary.is_empty() || summary == check.status.as_str() || check.status == Status::Crashed {
        return verdict(check.status).message();
    }
    built_in_summary(check).unwrap_or_else(|| summary.to_owned())
}

fn built_in_summary(check: &CheckResult) -> Option<String> {
    let meta = &check.meta;
    Some(match HealthText::of_check(&check.name)? {
        HealthText::CheckDatabaseConnectionCount => {
            HealthText::Connections.message_count(meta["connection_count"].as_u64()?, &[])
        }
        HealthText::CheckDatabaseTableSize => verdict(check.status).message(),
        HealthText::CheckDebugMode if meta["actual"].as_bool()? => HealthText::On.message(),
        HealthText::CheckDebugMode => HealthText::Off.message(),
        HealthText::CheckFlareErrorOccurrenceCount => HealthText::Errors.message_count(meta["count"].as_u64()?, &[]),
        HealthText::CheckRedisMemoryUsage => {
            HealthText::MemoryUsed.message_with(&[("size", &meta["memory_usage"].as_f64()?)])
        }
        _ => return None,
    })
}

fn verdict(status: Status) -> HealthText {
    match status {
        Status::Ok => HealthText::Healthy,
        Status::Warning => HealthText::Warning,
        Status::Failed => HealthText::Failing,
        Status::Crashed => HealthText::NotFinished,
        Status::Skipped => HealthText::Skipped,
    }
}

/// What a check found, under the value of its card: laravel-health's message of a check that it builds in, in the
/// plugin's words with the numbers that the check measured, or else the check's own message.
pub(crate) fn check_message(check: &CheckResult) -> Option<String> {
    if check.notification_message.is_empty() {
        // laravel-health reports the error of a check that crashed.
        return (check.status == Status::Crashed).then(|| HealthText::UnfinishedBody.message());
    }
    Some(built_in_message(check).unwrap_or_else(|| check.notification_message.clone()))
}

// laravel-health's messages that say the same whatever its checks measured, by the check that writes them.
fn fixed_message(kind: HealthText, message: &str) -> Option<HealthText> {
    Some(match (kind, message) {
        (HealthText::CheckBackups, "No backups found") => HealthText::NoBackups,
        (HealthText::CheckBackups, "Not enough backups found") => HealthText::TooFewBackups,
        (HealthText::CheckBackups, "Too many backups found") => HealthText::TooManyBackups,
        (HealthText::CheckBackups, "The youngest backup was too old") => HealthText::NewestBackupTooOld,
        (HealthText::CheckBackups, "The oldest backup was too young") => HealthText::OldestBackupTooRecent,
        (HealthText::CheckBackups, "Backups are not large enough") => HealthText::BackupsTooSmall,
        (HealthText::CheckCache, "Could not open the application cache store") => HealthText::CacheStoreUnavailable,
        (HealthText::CheckCache, "Could not write, read and remove an application cache value") => {
            HealthText::CacheUnusable
        }
        (HealthText::CheckDatabase, "Could not connect to the database") => HealthText::DatabaseUnreachable,
        (HealthText::CheckQueue, "Queue jobs are not running recently") => HealthText::QueueStalled,
        (HealthText::CheckSchedule, "The schedule did not run recently") => HealthText::ScheduleStalled,
        _ => return None,
    })
}

fn built_in_message(check: &CheckResult) -> Option<String> {
    let kind = HealthText::of_check(&check.name)?;
    if let Some(text) = fixed_message(kind, &check.notification_message) {
        return Some(text.message());
    }
    let meta = &check.meta;
    Some(match kind {
        HealthText::CheckDatabaseConnectionCount => {
            HealthText::TooManyConnections.message_with(&[("count", &meta["connection_count"].as_u64()?)])
        }
        HealthText::CheckDatabaseSize => {
            HealthText::DatabaseTooLarge.message_with(&[("size", &meta["database_size"].as_f64()?)])
        }
        HealthText::CheckDatabaseTableSize => {
            let tables: Vec<_> = meta
                .as_array()?
                .iter()
                .filter(|table| table["actualSize"].as_f64() > table["maxSize"].as_f64())
                .filter_map(|table| table["name"].as_str())
                .collect();
            HealthText::TablesTooLarge.message_with(&[("tables", &tables.join(", "))])
        }
        HealthText::CheckDebugMode if meta["actual"].as_bool()? => HealthText::DebugModeOn.message(),
        HealthText::CheckDebugMode => HealthText::DebugModeOff.message(),
        HealthText::CheckEnvironment => HealthText::WrongEnvironment.message_with(&[
            ("actual", &meta["actual"].as_str()?),
            ("expected", &meta["expected"].as_str()?),
        ]),
        HealthText::CheckFlareErrorOccurrenceCount => {
            HealthText::TooManyErrors.message_with(&[("count", &meta["count"].as_u64()?)])
        }
        HealthText::CheckRedisMemoryUsage => {
            HealthText::RedisMemory.message_with(&[("size", &meta["memory_usage"].as_f64()?)])
        }
        HealthText::CheckUsedDiskSpace => {
            HealthText::DiskAlmostFull.message_with(&[("percentage", &meta["disk_space_used_percentage"].as_u64()?)])
        }
        _ => return None,
    })
}
