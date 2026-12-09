use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::str::Str;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::category::keeps_catalog;
use crate::models::{Category, OrderItem, User};

/// Whether the store sells a product. Its label, color and icon are the same in the form's buttons
/// and the list's badges.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasColor,
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum ProductStatus {
    /// Still being written up; the store doesn't show it.
    #[color(Gray)]
    #[icon(Pencil)]
    Draft,
    #[color(Success)]
    #[icon(CircleCheck)]
    Active,
    /// No longer sold, and kept for the orders that hold it.
    #[color(Warning)]
    #[icon(Archive)]
    Archived,
}

/// Something the shop sells, found by its slug in URLs, as in `/admin/products/aria-headphones/edit`.
#[model(route_key = "slug")]
pub struct Product {
    pub id: i64,
    pub category_id: i64,
    pub name: String,
    pub slug: String,
    /// The stock-keeping unit that the warehouse labels the product with.
    pub sku: String,
    /// The store page's description, as HTML.
    pub description: Option<String>,
    pub price: Decimal,
    /// The units on the shelf.
    #[default]
    pub stock: i32,
    #[default]
    pub status: ProductStatus,
    /// Shown on the store's home page.
    #[default]
    pub featured: bool,
    /// The paths of the product's photos on the `public` disk, the first of them its cover.
    pub images: Option<Json<Vec<String>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// When the product went to the trash, from which an admin restores it.
    pub deleted_at: Option<Timestamp>,
    /// The colors the product comes in, as CSS colors such as `#1f2937`.
    pub colors: Option<Json<Vec<String>>>,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[has_many]
    pub order_items: HasMany<OrderItem>,
}

halogen::columns!(Product);

/// The catalog is the admins'; the rest of the team reads it.
pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        keeps_catalog(user)
    }

    pub fn update(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }

    pub fn delete(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }

    pub fn restore(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }

    pub fn force_delete(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }
}

#[factory(Product)]
pub struct ProductFactory;

/// An active product, in stock.
impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        let name = fake.words(3);
        create!(Product {
            category: Category::factory(),
            slug: name.slug(),
            sku: format!("SKU-{}", fake.unique().alphanumeric(6).to_uppercase()),
            name,
            price: fake.decimal(5..=500, 2),
            stock: fake.number(0..=100),
            status: ProductStatus::Active,
        })
    }
}
