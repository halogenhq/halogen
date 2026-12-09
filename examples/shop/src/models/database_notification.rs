use halogen::schema::Notification;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A notification that a member of the team keeps in the panel's bell, which `halogen::Database`
/// stores.
#[model(table = "notifications")]
#[halogen::database_notification(user = User)]
pub struct DatabaseNotification {
    pub id: Ulid,
    pub user_id: i64,
    pub data: Json<Notification>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
