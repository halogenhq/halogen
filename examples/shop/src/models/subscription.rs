use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::ToSpan;

use crate::models::Store;

#[model]
pub struct Subscription {
    pub id: i64,
    pub store_id: i64,
    pub ends_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub store: BelongsTo<Store>,
}

halogen::columns!(Subscription);

#[factory(Subscription)]
pub struct SubscriptionFactory;

impl SubscriptionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Subscription> {
        create!(Subscription {
            store: Store::factory(),
            ends_at: fake.future(1.month())
        })
    }
}
