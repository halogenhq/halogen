use laravel::lang;
use spatie_health::{CheckResult, Status};

/// The words of a check that laravel-health builds in, by the name that it gives the check.
fn built_in_label(name: &str) -> Option<&'static str> {
    Some(match name {
        "Backups" => "Backups",
        "Cache" => "Cache",
        "CpuLoad" => "CPU load",
        "Database" => "Database",
        "DatabaseConnectionCount" => "Database connections",
        "DatabaseSize" => "Database size",
        "DatabaseTableSize" => "Table sizes",
        "DebugMode" => "Debug mode",
        "Environment" => "Environment",
        "FlareErrorOccurrenceCount" => "Flare errors",
        "OptimizedApp" => "App optimization",
        "Queue" => "Queue",
        "RedisMemoryUsage" => "Redis memory",
        "Schedule" => "Schedule",
        "UsedDiskSpace" => "Disk space used",
        _ => return None,
    })
}

/// The name that a check's result shows: a built-in check's words in the request's locale, while it keeps
/// the name and the label that laravel-health gives it, or else the label that it registered with.
pub(crate) fn check_label(check: &CheckResult) -> String {
    match built_in_label(&check.name) {
        Some(label) if check.label == default_label(&check.name) => lang::get!(label),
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
        return lang::get!(verdict(check.status));
    }
    built_in_summary(check).unwrap_or_else(|| summary.to_owned())
}

fn built_in_summary(check: &CheckResult) -> Option<String> {
    let meta = &check.meta;
    Some(match check.name.as_str() {
        "DatabaseConnectionCount" => {
            lang::choice!(
                meta["connection_count"].as_u64()?,
                ":count connection",
                ":count connections"
            )
        }
        "DatabaseTableSize" => lang::get!(verdict(check.status)),
        "DebugMode" if meta["actual"].as_bool()? => lang::get!("On"),
        "DebugMode" => lang::get!("Off"),
        "FlareErrorOccurrenceCount" => lang::choice!(meta["count"].as_u64()?, ":count error", ":count errors"),
        "RedisMemoryUsage" => {
            lang::get!(":size MB used", size = meta["memory_usage"].as_f64()?)
        }
        _ => return None,
    })
}

fn verdict(status: Status) -> &'static str {
    match status {
        Status::Ok => "Healthy",
        Status::Warning => "Warning",
        Status::Failed => "Failing",
        Status::Crashed => "Didn't finish",
        Status::Skipped => "Skipped",
    }
}

/// What a check found, under the value of its card: laravel-health's message of a check that it builds in, in the
/// plugin's words with the numbers that the check measured, or else the check's own message.
pub(crate) fn check_message(check: &CheckResult) -> Option<String> {
    if check.notification_message.is_empty() {
        // laravel-health reports the error of a check that crashed.
        return (check.status == Status::Crashed).then(|| lang::get!("The log has the error."));
    }
    Some(built_in_message(check).unwrap_or_else(|| check.notification_message.clone()))
}

// laravel-health's messages that say the same whatever its checks measured, by the check that writes them.
fn fixed_message(check: &str, message: &str) -> Option<&'static str> {
    Some(match (check, message) {
        ("Backups", "No backups found") => "No backups found.",
        ("Backups", "Not enough backups found") => "Not enough backups found.",
        ("Backups", "Too many backups found") => "Too many backups found.",
        ("Backups", "The youngest backup was too old") => "The newest backup is too old.",
        ("Backups", "The oldest backup was too young") => "The oldest backup is too recent.",
        ("Backups", "Backups are not large enough") => "No backup is large enough.",
        ("Cache", "Could not open the application cache store") => "Couldn't open the cache store.",
        ("Cache", "Could not write, read and remove an application cache value") => {
            "Couldn't write, read and remove a cache value."
        }
        ("Database", "Could not connect to the database") => "Couldn't connect to the database.",
        ("Queue", "Queue jobs are not running recently") => "The queue's jobs haven't run recently.",
        ("Schedule", "The schedule did not run recently") => "The schedule hasn't run recently.",
        _ => return None,
    })
}

fn built_in_message(check: &CheckResult) -> Option<String> {
    if let Some(text) = fixed_message(&check.name, &check.notification_message) {
        return Some(lang::get!(text));
    }
    let meta = &check.meta;
    Some(match check.name.as_str() {
        "DatabaseConnectionCount" => {
            lang::get!(
                "Too many database connections (:count).",
                count = meta["connection_count"].as_u64()?
            )
        }
        "DatabaseSize" => {
            lang::get!(
                "The database is too large (:size GB).",
                size = meta["database_size"].as_f64()?
            )
        }
        "DatabaseTableSize" => {
            let tables: Vec<_> = meta
                .as_array()?
                .iter()
                .filter(|table| table["actualSize"].as_f64() > table["maxSize"].as_f64())
                .filter_map(|table| table["name"].as_str())
                .collect();
            lang::get!("These tables are too large: :tables.", tables = tables.join(", "))
        }
        "DebugMode" if meta["actual"].as_bool()? => lang::get!("Debug mode is on, and should be off."),
        "DebugMode" => lang::get!("Debug mode is off, and should be on."),
        "Environment" => lang::get!(
            "The environment is :actual, and should be :expected.",
            actual = meta["actual"].as_str()?,
            expected = meta["expected"].as_str()?
        ),
        "FlareErrorOccurrenceCount" => {
            lang::get!("Too many errors on Flare (:count).", count = meta["count"].as_u64()?)
        }
        "RedisMemoryUsage" => {
            lang::get!("Redis uses :size MB of memory.", size = meta["memory_usage"].as_f64()?)
        }
        "UsedDiskSpace" => {
            lang::get!(
                "The disk is almost full (:percentage% used).",
                percentage = meta["disk_space_used_percentage"].as_u64()?
            )
        }
        _ => return None,
    })
}
