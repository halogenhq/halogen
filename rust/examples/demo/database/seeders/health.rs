use halogen_health::spatie_health::stores::{HealthHistory, HistoryModel};
use halogen_health::spatie_health::{CheckResult, Snapshot};

use super::at;

/// The health checks' last three mornings. The disk ran low on the second, until someone cleared the old
/// workbooks.
pub async fn health() -> laravel::Result<()> {
    for (days, disk) in [(-2, 64), (-1, 83), (0, 41)] {
        let used = format!("{disk}%");
        let disk = if disk > 70 {
            CheckResult::make().warning(format!("The disk is almost full ({used} used)."))
        } else {
            CheckResult::make().ok("")
        };
        let checks = [
            ("Database", "Database", CheckResult::make().ok("")),
            ("Cache", "Cache", CheckResult::make().ok("")),
            ("UsedDiskSpace", "Used Disk Space", disk.short_summary(used)),
        ];
        HealthHistory::store(&Snapshot {
            finished_at: at(days, 5, 0)?.as_second().unsigned_abs(),
            check_results: checks
                .map(|(name, label, check)| CheckResult {
                    name: name.into(),
                    label: label.into(),
                    ..check
                })
                .into(),
        })
        .await?;
    }
    Ok(())
}
