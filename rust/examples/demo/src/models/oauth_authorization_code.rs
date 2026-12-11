use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// An authorization code, which its AI client exchanges once for tokens.
#[model(table = "halogen_oauth_authorization_codes")]
pub struct OauthAuthorizationCode {
    pub id: Ulid,
    pub user_id: i64,
    pub oauth_client_id: Ulid,
    #[serde(skip)]
    pub code_hash: String,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub scopes: Json<Grant>,
    pub resource: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
}
