use halogen::{HasTenants, Tenant};
use laravel::auth::{Access, policy};
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::str::Str;
use laravel::time::Timestamp;

use crate::models::User;

/// A store whose staff belong through the `store_user` table.
#[model(route_key = "slug")]
pub struct Store {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub logo: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}

impl Tenant for Store {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn avatar_url(&self) -> Option<String> {
        self.logo.clone()
    }
}

impl HasTenants<Store> for User {
    async fn tenants(&self) -> laravel::Result<Vec<Store>> {
        let query = Store::query().order_by(Store::name.asc());
        if self.is_admin() {
            return query.get().await;
        }
        query
            .has_where(Store::users, User::id.eq(self.id))
            .get()
            .await
    }

    async fn can_access_tenant(&self, store: &Store) -> laravel::Result<bool> {
        if self.is_admin() {
            return Ok(true);
        }
        Store::query()
            .has_where(Store::users, User::id.eq(self.id))
            .filter(Store::id.eq(store.id))
            .exists()
            .await
    }
}

pub struct StorePolicy;

#[policy]
impl StorePolicy {
    pub fn create(user: &User) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin opens a store."),
        }
    }

    pub fn update(user: &User) -> bool {
        user.is_admin()
    }
}

#[factory(Store)]
pub struct StoreFactory;

impl StoreFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Store> {
        let name = fake.unique().word();
        create!(Store {
            slug: name.slug(),
            name
        })
    }
}
