use app::*;
//#region upgrade/0-4/stores-before
use halogen::events::{FieldChange, Origin};
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

#[model(table = "activity_log")]
#[halogen::activity_log(user = User)]
pub struct ActivityEntry {
    pub id: Ulid,
    pub user_id: Option<i64>,
    pub panel: String,
    pub resource: Option<String>,
    pub record_key: Option<String>,
    pub event: String,
    pub batch: Option<String>,
    pub tenant: Option<String>,
    pub origin: Option<Json<Origin>>,
    pub changes: Json<Vec<FieldChange>>,
    pub created_at: Timestamp,
}
//#endregion upgrade/0-4/stores-before

fn main() {}
