use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Store;

#[model]
pub struct Supplier {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub stores: BelongsToMany<Store>,
}

halogen::columns!(Supplier);

#[factory(Supplier)]
pub struct SupplierFactory;

impl SupplierFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Supplier> {
        create!(Supplier {
            name: fake.company(),
            email: fake.unique().email()
        })
    }
}
