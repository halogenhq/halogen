use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// How a user arranges a dashboard of a panel.
#[model(table = "dashboard_layouts")]
#[derive(halogen::DashboardLayoutStore)]
pub struct DashboardLayout {
    pub id: Ulid,
    pub user_id: i64,
    pub panel: String,
    pub dashboard: String,
    pub widgets: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
