use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// An OAuth access token and its refresh token, with which an AI client acts as a member
/// of staff.
#[model(table = "halogen_oauth_tokens")]
pub struct OauthToken {
    pub id: Ulid,
    pub user_id: i64,
    pub oauth_client_id: Ulid,
    #[serde(skip)]
    pub token_hash: String,
    #[serde(skip)]
    pub refresh_token_hash: Option<String>,
    pub scopes: Json<Grant>,
    pub resource: String,
    pub expires_at: Timestamp,
    pub refresh_expires_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
