//#region upgrade/0-3/2
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use app::models::Store;

#[model]
pub struct Coupon {
    pub id: i64,
    pub store_id: i64,
    pub code: String,
    pub percent_off: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub store: BelongsTo<Store>,
}

halogen::columns!(Coupon);
//#endregion upgrade/0-3/2
fn main() {}
