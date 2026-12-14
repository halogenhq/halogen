use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A user of an organization's identity provider linked to a member of staff, whom its
/// grants act as.
#[model(table = "halogen_oauth_identities")]
pub struct OauthIdentity {
    pub id: Ulid,
    pub user_id: i64,
    pub issuer: String,
    pub tenant: Option<String>,
    pub subject: String,
    pub created_at: Timestamp,
}
