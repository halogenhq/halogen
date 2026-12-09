use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Store;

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

#[factory(Coupon)]
pub struct CouponFactory;

impl CouponFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Coupon> {
        create!(Coupon {
            store: Store::factory(),
            code: fake.unique().word(),
            percent_off: 10
        })
    }
}
