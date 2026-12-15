//#region integrations/access/2
use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A team member's personal access token, with which an AI client such as Claude Code
/// acts as them, within the token's grant and never beyond their own policies.
#[model(table = "halogen_access_tokens")]
#[derive(halogen::AccessTokenStore)]
#[access_token(user = User)]
pub struct AccessToken {
    pub id: Ulid,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub scopes: Json<Grant>,
    pub expires_at: Timestamp,
    pub last_used_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
//#endregion integrations/access/2
