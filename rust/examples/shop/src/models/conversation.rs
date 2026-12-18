//#region integrations/assistant/conversation-model
use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A user's conversation with the panel's assistant, in one panel and tenant.
#[model(table = "halogen_conversations")]
#[derive(halogen::ConversationStore)]
pub struct Conversation {
    pub id: Ulid,
    pub user_id: i64,
    pub panel: String,
    #[serde(skip)]
    pub title: Encrypted<String>,
    pub running_message_id: Option<Ulid>,
    pub last_message_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
//#endregion integrations/assistant/conversation-model
