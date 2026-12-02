use halogen::events::FieldChange;
use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;

/// A write that the audit log keeps: one of the panel's write events, which `crate::listeners`
/// stores inside the write's transaction, or a note of a job that a save started.
#[model]
pub struct AuditEntry {
    pub id: i64,
    /// `created`, `updated` or `deleted`, or `post_saved` for the job's note.
    pub event: String,
    /// The panel's path, such as `/admin`.
    pub panel: String,
    /// The resource's slug, such as `posts`.
    pub resource: String,
    pub record_key: String,
    /// The key of the user who wrote the record.
    pub actor: Option<String>,
    pub changes: Json<Vec<FieldChange>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
