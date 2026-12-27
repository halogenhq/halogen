use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A message of a discussion of a record or a page, in Markdown, which may reply to another and
/// mention users.
#[model(table = "halogen_discussion_messages")]
#[derive(halogen::DiscussionStore)]
pub struct DiscussionMessage {
    pub id: Ulid,
    pub user_id: Option<i64>,
    pub panel: String,
    pub context_type: String,
    pub context_key: String,
    pub parent_id: Option<Ulid>,
    pub body: String,
    pub mentions: Json<Vec<serde_json::Value>>,
    pub answers_id: Option<Ulid>,
    pub answer_status: Option<String>,
    pub answer_read: Option<Json<serde_json::Value>>,
    pub edited_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
