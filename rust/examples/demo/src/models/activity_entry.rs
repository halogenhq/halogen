use halogen::events::{FieldChange, Origin};
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// An entry of the newsroom's activity log: who did what to which record, and which fields changed,
/// as the panel records each of its writes, actions and security events, or as `ReindexPost` notes
/// the website's search index catching up with a save.
#[model(table = "activity_log")]
#[derive(halogen::ActivityLogStore)]
pub struct ActivityEntry {
    pub id: Ulid,
    pub user_id: Option<i64>,
    pub panel: String,
    pub resource: Option<String>,
    pub record_key: Option<String>,
    pub record_title: Option<String>,
    pub event: String,
    pub batch: Option<String>,
    pub tenant: Option<String>,
    pub origin: Option<Json<Origin>>,
    pub changes: Json<Vec<FieldChange>>,
    pub restored_from: Option<String>,
    pub created_at: Timestamp,
}
