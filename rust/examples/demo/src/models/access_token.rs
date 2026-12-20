use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A personal access token of the newsroom or of the portal, with which an AI client such as Claude Code acts
/// as its user in that panel alone, within the token's grant and never beyond their own policies.
#[model(table = "halogen_access_tokens")]
#[derive(halogen::AccessTokenStore)]
pub struct AccessToken {
    pub id: Ulid,
    pub user_id: i64,
    pub panel: String,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub scopes: Json<Grant>,
    pub expires_at: Timestamp,
    pub last_used_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
