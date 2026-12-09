use laravel::auth::{Access, policy};
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::str::Str;
use laravel::time::Timestamp;

use crate::models::category::keeps_catalog;
use crate::models::{Product, User};

/// A label that the store's search and collections find products by, such as Wireless or Gift idea,
/// linked to its products through the `product_tag` join table.
#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub products: BelongsToMany<Product>,
}

halogen::columns!(Tag);

/// The tags are the catalog's, so the admins keep them; the rest of the team reads them.
pub struct TagPolicy;

#[policy]
impl TagPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        keeps_catalog(user)
    }

    pub fn update(user: &User, _tag: &Tag) -> Access {
        keeps_catalog(user)
    }

    pub fn delete(user: &User, _tag: &Tag) -> Access {
        keeps_catalog(user)
    }
}

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        let name = fake.unique().word();
        create!(Tag {
            slug: name.slug(),
            name,
        })
    }
}
