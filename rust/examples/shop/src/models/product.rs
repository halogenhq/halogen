use std::collections::BTreeMap;

use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{
    BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, join_row,
    model,
};
use laravel::numeric::Decimal;
use laravel::str::Str;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{Category, OrderItem, Tag, User, keeps_catalog};

/// Whether the store sells a product. Its label, color and icon are the same in the
/// form's buttons and the list's badges.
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

/// Something the shop sells, found by its slug in URLs, as in
/// `/admin/products/aria-headphones/edit`.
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
    /// The paths of the product's photos on the `public` disk, the first of them its
    /// cover.
    pub images: Option<Json<Vec<String>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// The price while the product is on sale, from `sale_starts_at` to `sale_ends_at`.
    pub sale_price: Option<Decimal>,
    pub sale_starts_at: Option<Timestamp>,
    pub sale_ends_at: Option<Timestamp>,
    /// The path of the product's manual, a PDF on the `public` disk.
    pub manual: Option<String>,
    /// The name the manual's file had when it was uploaded, which the store downloads it
    /// under.
    pub manual_name: Option<String>,
    /// The stock the warehouse keeps: it reorders below the low end, up to the high end.
    pub stock_levels: Option<Json<[i32; 2]>>,
    /// What the shop pays its supplier for one, which only the admins see.
    pub cost: Option<Decimal>,
    /// Words the store's search matches besides the name, such as "earbuds" for
    /// headphones, joined by commas as the page's meta keywords read.
    pub keywords: Option<String>,
    /// The specifications table of the store page, as "Weight" and "250 g".
    pub specifications: Option<Json<BTreeMap<String, String>>>,
    /// JSON-LD that the store page adds to the product's own for search engines.
    pub structured_data: Option<String>,
    /// When the product went to the trash, from which an admin restores it.
    pub deleted_at: Option<Timestamp>,
    /// The colors the product comes in, as CSS colors such as `#1f2937`.
    pub colors: Option<Json<Vec<String>>>,
    //#region forms/translatable-fields/model
    /// The line under the name on the store page, in each of the shop's languages, as
    /// `{"en": "Soft linen, washed", "vi": "Vải lanh mềm, đã giặt"}`.
    pub summary: Option<Json<Value>>,
    //#endregion forms/translatable-fields/model
    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[has_many]
    pub order_items: HasMany<OrderItem>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag, ProductTag>,
}

/// A product's tag, the row of `product_tag` that links them.
#[join_row(table = "product_tag")]
pub struct ProductTag {
    /// Whether the team chose the tag on the product's form, which the store lists first.
    #[default]
    pub curated: bool,
}

/// The catalog is the admins'; the rest of the team reads it.
pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _product: &Product) -> bool {
        true
    }

    /// What the shop pays for its products is the admins' business.
    pub fn view_cost(user: &User) -> bool {
        user.is_admin()
    }

    //#region resources/drafts-and-publishing/ability
    /// Only an admin puts a product on sale.
    pub fn publish(user: &User) -> bool {
        user.is_admin()
    }
    //#endregion resources/drafts-and-publishing/ability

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
