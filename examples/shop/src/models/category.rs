use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Str;
use laravel::time::Timestamp;

use crate::models::{Product, User};

/// A shelf of the catalog, such as Audio, or Headphones under it.
#[model]
pub struct Category {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// The shelf's accent on the store, as CSS hex.
    pub color: Option<String>,
    /// The path of the shelf's banner on the `public` disk.
    pub image: Option<String>,

    #[belongs_to(foreign_key = "parent_id")]
    pub parent: BelongsTo<Option<Category>>,
    #[has_many]
    pub products: HasMany<Product>,
}

halogen::columns!(Category);

/// The catalog is the admins'; the rest of the team reads it.
pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        keeps_catalog(user)
    }

    pub fn update(user: &User, _category: &Category) -> Access {
        keeps_catalog(user)
    }

    pub fn delete(user: &User, _category: &Category) -> Access {
        keeps_catalog(user)
    }
}

/// Whether the user may change the catalog, which only admins do.
pub(crate) fn keeps_catalog(user: &User) -> Access {
    match user.is_admin() {
        true => Access::allow(),
        false => Access::deny("Only an admin changes the catalog."),
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        let name = fake.unique().word();
        create!(Category {
            slug: name.slug(),
            name,
        })
    }
}
