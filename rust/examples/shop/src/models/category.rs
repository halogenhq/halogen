use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Str;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Product, User};

/// A wide picture with a heading, which opens a category's page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct BannerBlock {
    pub heading: String,
    #[serde(default)]
    pub subheading: Option<String>,
    /// The path of the banner's picture on the `public` disk.
    #[serde(default)]
    pub image: Option<String>,
}

/// A passage of text on a category's page, in Markdown.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct TextBlock {
    pub content: String,
}

/// One of the catalog's products, shown as a card on a category's page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct ProductBlock {
    pub product_id: i64,
    /// A line above the card, such as "Our pick for the gym".
    #[serde(default)]
    pub note: Option<String>,
}

/// The blocks a category's page on the store is built from, in order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Blocks)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum PageBlock {
    Banner(BannerBlock),
    Text(TextBlock),
    Product(ProductBlock),
}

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
    /// The shelf's icon in the store's menu, by its name.
    pub icon: Option<String>,
    /// The path of the shelf's banner on the `public` disk.
    pub image: Option<String>,
    /// The category's page on the store, block by block.
    pub page: Option<Json<Vec<PageBlock>>>,
    /// Where the category stands among its siblings in the store's menu, first at 0.
    #[default]
    pub position: i32,

    #[belongs_to(foreign_key = "parent_id")]
    pub parent: BelongsTo<Option<Category>>,
    #[has_many]
    pub products: HasMany<Product>,
}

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

    pub fn reorder(user: &User) -> Access {
        keeps_catalog(user)
    }
}

/// Whether the user may change the catalog, which only admins do.
pub fn keeps_catalog(user: &User) -> Access {
    if user.is_admin() {
        Access::allow()
    } else {
        Access::deny("Only an admin changes the catalog.")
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
