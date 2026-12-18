use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A message of a conversation with the assistant: what the browser draws, and what the provider
/// needs again.
#[model(table = "halogen_conversation_messages")]
pub struct ConversationMessage {
    pub id: Ulid,
    pub conversation_id: Ulid,
    pub position: i32,
    pub role: String,
    pub status: String,
    #[serde(skip)]
    pub parts: Encrypted<serde_json::Value>,
    #[serde(skip)]
    pub steps: Encrypted<serde_json::Value>,
    pub input_tokens: i32,
    pub output_tokens: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
