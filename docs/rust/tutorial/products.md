---
title: Manage products and categories
description: Build catalog models, tree-based category choices, a product form and a searchable, sortable product table.
type: tutorial
related:
  - forms/tree-selects
  - tables/search
  - resources/simple-resources
  - tutorial/roles
prerequisites:
  - tutorial/set-up
---

Add Shop's catalog: products with prices, stock and media, organized in nested categories. The panel will show a searchable product table and category forms in modals.

![Shop's product form with details, inventory, media, status and category choices.](../../../art/product-light.webp)

## Before you start

Finish [Set up the shop](set-up.md). Keep its team accounts, empty dashboard and panel provider registration.

## Products and categories have storage

Generate the two migrations, then use these definitions in dependency order:

```shell
laravel make:migration create_categories_table
laravel make:migration create_products_table
```

```rust,standalone_crate {title="database/migrations/0001_01_01_000004_create_categories_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table
                .foreign_id("parent_id")
                .nullable()
                .references("categories")
                .null_on_delete();
            table.string("name");
            table.string("slug").unique();
            table.timestamps();

            table.index(["parent_id"]);
        })
        .await
}
# fn main() {}
```

```rust,standalone_crate {title="database/migrations/0001_01_01_000005_create_products_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.foreign_id("category_id").constrained();
            table.string("name");
            table.string("slug").unique();
            table.string("sku").length(32).unique();
            table.text("description").nullable();
            table.decimal("price", 10, 2);
            table.integer("stock").default(0);
            table.string("status").default("draft");
            table.boolean("featured").default(false);
            table.json("images").nullable();
            table.timestamps();

            table.index(["name"]);
        })
        .await
}
# fn main() {}
```


Categories exist before the product foreign key is created. Category parents are nullable, allowing top-level branches. Product slugs and SKUs are unique values rather than display-only labels.

For PostgreSQL's accent-insensitive contains search, add the extension migration before the tables:

```rust,standalone_crate {title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"}
use laravel::db::{Driver, Transaction};

/// PostgreSQL's accent-insensitive search needs `unaccent`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS unaccent")
            .statement()
            .await?;
    }
    Ok(())
}
# fn main() {}
```


The driver check leaves other engines alone. These declarations compile before migration runs; database extension permissions are checked when you apply them.

## Models carry catalog types and factories

Write the product model, status enum, policy and factory:

```rust,standalone_crate {title="src/models/product.rs"}
# use app::*;
use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::str::Str;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, User};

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
    /// Kept for order history and hidden from the storefront.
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

    #[belongs_to]
    pub category: BelongsTo<Category>,
}

/// Every member of the team keeps the catalog, until the next chapter narrows it.
pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _product: &Product) -> bool {
        true
    }

    pub fn delete(_user: &User, _product: &Product) -> bool {
        true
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
# fn main() {}
```


Write its category counterpart:

```rust,standalone_crate {title="src/models/category.rs"}
# use app::*;
use laravel::auth::policy;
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

    #[belongs_to(foreign_key = "parent_id")]
    pub parent: BelongsTo<Option<Category>>,
    #[has_many]
    pub products: HasMany<Product>,
}

/// Every member of the team keeps the catalog, until the next chapter narrows it.
pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _category: &Category) -> bool {
        true
    }

    pub fn delete(_user: &User, _category: &Category) -> bool {
        true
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
# fn main() {}
```


Declare both modules in `src/models/mod.rs`. Export `Product`, `ProductStatus`, `ProductPolicy`, `ProductFactory`, `Category`, `CategoryPolicy` and `CategoryFactory`. Both declarations must exist before checking their reciprocal relationship types.

The temporary policies let either role maintain the catalog. The [roles chapter](roles.md) narrows writes to admins. The typed columns produced by `#[model]` are the columns used by the form and table.

## The store has catalog data

Take [`database/seeders/catalog.rs`](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/catalog.rs) from the matching Shop source. Declare and export `catalog`, then call it after the team seeder:

```rust,standalone_crate {title="database/seeders/mod.rs"}
# use app::seeders::{catalog, team};
use laravel::db::seeder;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    team().await?;
    catalog().await?; // [!code ++]

    Ok(())
}
# fn main() {}
```


:::warning
Resetting with `migrate:fresh --seed` replaces all records in the configured database. Use the tutorial's disposable development connection.
:::

```shell
laravel migrate:fresh --seed
```


The deterministic catalog contains eight categories and eighteen products. Media paths in the seed need the matching sample files from Shop's public assets if you want those images to display.

## Products have a typed form and table

Write the product resource:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{
    ContainerSize, Derive, FileUpload, Flex, Form, Group, Money, RichEditor,
    RichEditorTool, Section, Select, TextInput, Toggle, ToggleButtons,
};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{HasColor, HasIcon, HasOptions, Icon};

use crate::admin::Department;
use crate::models::{Category, Product, ProductPolicy, ProductStatus};

/// What `Derive::Slug` writes: lowercase letters, marks and digits of any script,
/// between single dashes, as "Café Crème" gives `café-crème`.
const SLUG: &str =
    r"^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$";

/// The catalog. A product is written in a wide column beside an aside that keeps its
/// status and its category in view.
#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    navigation_icon = Icon::Package,
    navigation_group = Department::Catalog,
    navigation_sort = 1,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        use RichEditorTool::*;

        form.components((Flex::new().from(ContainerSize::Xl3).schema((
            Group::new().schema((
                Section::new("Details").columns(2).schema((
                    TextInput::new(Product::name).required().max_length(255),
                    TextInput::new(Product::slug)
                        .derive_from(Product::name, Derive::Slug)
                        .required()
                        .max_length(255)
                        .regex(SLUG)
                        .unique(),
                    RichEditor::new(Product::description)
                        .toolbar_buttons(&[
                            &[Bold, Italic, Link],
                            &[H2, H3, BulletList, OrderedList],
                            &[Undo, Redo],
                        ])
                        .column_span_full(),
                )),
                Section::new("Pricing & inventory").columns(3).schema((
                    TextInput::new(Product::price)
                        .prefix("$")
                        .required()
                        .min_value(0.0)
                        .mask(Money {
                            thousands: ',',
                            decimal: '.',
                            precision: 2,
                        }),
                    TextInput::new(Product::sku)
                        .label("SKU")
                        .required()
                        .max_length(32)
                        .unique(),
                    TextInput::new(Product::stock)
                        .min_value(0)
                        .default(0)
                        .suffix("units")
                        .helper_text("Reordered below 10 units."),
                )),
                Section::new("Media").schema((FileUpload::new(Product::images)
                    .hidden_label()
                    .image()
                    .disk("public")
                    .directory("products")
                    .reorderable()
                    .max_files(8),)),
            )),
            Group::new().without_grow().schema((
                Section::new("Status").schema((
                    ToggleButtons::new(Product::status)
                        .options(ProductStatus::options())
                        .colors(ProductStatus::colors())
                        .icons(ProductStatus::icons())
                        .default(ProductStatus::Draft)
                        .grouped()
                        .hidden_label(),
                    Toggle::new(Product::featured)
                        .helper_text("Shown on the store's home page."),
                )),
                Section::new("Organization").schema((Select::tree(
                    Product::category_id,
                    Category::name,
                    Category::parent_id,
                )
                .label("Category")
                .required(),)),
            )),
        )),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((
                TextColumn::new(Product::name)
                    .description(Product::sku)
                    .sortable()
                    .searchable(),
                TextColumn::relationship(Product::category, Category::name)
                    .label("Category"),
                TextColumn::new(Product::price).money("USD").sortable(),
                TextColumn::new(Product::stock).numeric(0).sortable(),
                TextColumn::new(Product::status)
                    .badge()
                    .labels(ProductStatus::options())
                    .colors(ProductStatus::colors())
                    .sortable(),
            ))
            .filters((
                SelectFilter::new(Product::status).options(ProductStatus::options()),
                SelectFilter::relationship(Product::category, Category::name)
                    .label("Category"),
            ))
    }
}
# fn main() {}
```


Name and SKU validation runs on the server. The slug derives from the name until edited; it must remain unique. Price has a nonnegative numeric rule and a money mask. The table formats money and status without changing the stored values.

The category tree uses `Category::parent_id` to arrange choices, while the field writes `Product::category_id`. [Tree choices](../forms/tree-selects.md) describes the scoping and cycle rules. Product images use the application's public disk because they are catalog media, rather than private working files.

## Categories edit in modals under the catalog

Use this category resource with its parent tree:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Derive, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Category, CategoryPolicy};

/// The catalog's shelves, in a tree. A category is a few fields, so the list creates and
/// edits them in its modal, with no page of their own.
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple, // [!code ++]
    navigation_icon = Icon::FolderTree,
    navigation_group = Department::Catalog,
    navigation_sort = 2,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .required()
                .max_length(255)
                .unique(),
            Select::tree(
                Category::parent_id,
                Category::name,
                Category::parent_id,
            ) // [!code ++]
                .label("Parent") // [!code ++]
                .ignore_record(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            TextColumn::relationship(Category::parent, Category::name)
                .label("Parent")
                .placeholder("Top level"),
            TextColumn::count(Category::products)
                .label("Products")
                .sortable(),
        ))
    }
}
# fn main() {}
```


Declare and export both resource modules in `src/admin/resources/mod.rs`. Register them and the Catalog navigation group:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use app::admin::{dashboard, resources};
use halogen::{Colors, Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        .colors(Colors::new().primary("#3654d5"))
        .navigation_groups([
            NavigationGroup::new(Department::Catalog).icon(Icon::Store), // [!code ++]
        ])
        .dashboard::<dashboard::ShopDashboard>()
        .resource::<resources::ProductResource>() // [!code ++]
        .resource::<resources::CategoryResource>()
}
# fn main() {}
```


Open **Products** and search part of a name. Sort by price and filter by status. Edit a product and choose a nested category; its table row displays the related category name.

Open **Categories** and edit a branch in its modal. The parent tree excludes that record and its descendants, and the server rejects a choice that would create a cycle. Registering CategoryResource is also what gives product category choices their resource scope.

## What you built

- Product and category storage with typed models and factories.
- A deterministic catalog seed.
- A product form and searchable, sortable table.
- Category modals with scoped parent-tree choices.

## Next

[Decide who does what](roles.md)
