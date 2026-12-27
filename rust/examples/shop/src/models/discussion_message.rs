//#region panels/collaboration/mention-search
use halogen::json::Value;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A message of the discussion of a record or a page, in Markdown, which may reply to
/// another and mention members of the team.
#[model(table = "halogen_discussion_messages")]
#[derive(halogen::DiscussionStore)]
#[discussion(search = [User::name, User::email])]
pub struct DiscussionMessage {
    pub id: Ulid,
    pub user_id: Option<i64>,
    pub panel: String,
    pub context_type: String,
    pub context_key: String,
    pub parent_id: Option<Ulid>,
    pub body: String,
    pub mentions: Json<Vec<Value>>,
    pub answers_id: Option<Ulid>,
    pub answer_status: Option<String>,
    pub answer_read: Option<Json<Value>>,
    pub edited_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
//#endregion panels/collaboration/mention-search
