use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// What a member of staff, or their organization's identity provider, lets an AI client
/// do as them at one of the panel's servers.
#[model(table = "halogen_oauth_consents")]
pub struct OauthConsent {
    pub id: Ulid,
    pub user_id: i64,
    pub oauth_client_id: Ulid,
    pub resource: String,
    pub scopes: Json<Grant>,
    pub issuer: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
