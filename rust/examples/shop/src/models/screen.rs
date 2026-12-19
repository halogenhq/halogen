//#region integrations/screens/model
use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A screen that a member of the team saved from the assistant: its queries, which each viewer's
/// own reads fill.
#[model(table = "halogen_screens")]
#[derive(halogen::ScreenStore)]
pub struct Screen {
    pub id: Ulid,
    pub user_id: i64,
    pub panel: String,
    #[serde(skip)]
    pub title: Encrypted<String>,
    #[serde(skip)]
    pub screen: Encrypted<serde_json::Value>,
    pub shared: bool,
    pub pinned: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
//#endregion integrations/screens/model
