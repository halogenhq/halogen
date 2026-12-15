//#region integrations/oauth/2
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// An AI client that staff connect to the shop's MCP server, such as Claude, known by its
/// metadata document or registered, which holds the store of the panel's OAuth server.
#[model(table = "halogen_oauth_clients")]
#[derive(halogen::OauthStore)]
#[oauth(user = User)]
pub struct OauthClient {
    pub id: Ulid,
    pub client_id: String,
    pub name: String,
    pub client_uri: Option<String>,
    pub logo_uri: Option<String>,
    pub redirect_uris: Json<Vec<String>>,
    pub is_registered: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
//#endregion integrations/oauth/2
