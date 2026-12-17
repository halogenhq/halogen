use halogen_operations::spatie_schedule_monitor::ScheduleMonitor;
use laravel::db::Connection;

// Outside a transaction, which MySQL would end at the monitor's first table.
pub async fn migrate(_connection: &Connection) -> laravel::Result<()> {
    laravel::resolve::<ScheduleMonitor>().await?.migrate().await
}
