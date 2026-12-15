use halogen::schema::props::TableState;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A list's state that a user keeps under a name, which the list's Views menu applies.
#[model(table = "saved_views")]
#[derive(halogen::SavedViewStore)]
#[saved_view(user = User)]
pub struct SavedView {
    pub id: Ulid,
    pub user_id: i64,
    pub panel: String,
    pub resource: String,
    pub name: String,
    pub state: Json<TableState>,
    pub shared: bool,
    pub is_default: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
