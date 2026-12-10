---
title: Manage products
description: Create Shop's catalog tables and models, seed products and categories, and register a product form and searchable list.
type: tutorial
related:
  - resources/create-a-resource
  - forms/index
  - tables/index
  - tutorial/roles
prerequisites:
  - tutorial/set-up
  - resources/index
---

This chapter gives Shop its catalog: products and categories, a seeded set of both, and the pages that manage them. The product form holds a description, a price, the stock and photos, and the product list searches, sorts and filters. Both resources sit under **Catalog** in the sidebar.

![The product edit form with Details, Pricing & inventory and Media beside Status and Organization](../../art/product-light.webp)

## Before you start

Finish [Set up the shop](set-up.md), which ends with two team accounts that open the empty panel.

## The catalog has tables

Generate the migrations for categories and products, in that order:

```shell
laravel make:migration create_categories_table
laravel make:migration create_products_table
```

Generated file names start with the time of their creation; the titles below use Shop's names. A category may have a parent, and each product needs a category:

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

PostgreSQL's search ignores accents through the `unaccent` extension. Generate its migration with `laravel make:migration create_unaccent_extension` and write it as:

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

The extension's migration does nothing on the other engines. MySQL and MariaDB ignore accents through their collations, and SQLite's default search keeps them. Save the three files before you add the models; seeding the catalog below creates their tables.

## Products and categories have models

Write the product model with its status enum, its policy and its factory:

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

Write the category model with its parent and its products:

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

Declare `mod category;` and `mod product;` in `src/models/mod.rs`. Export `Category`, `CategoryFactory` and `CategoryPolicy` from `category`, and `Product`, `ProductFactory`, `ProductPolicy` and `ProductStatus` from `product`.

Run `cargo check` to compile both models. `#[model]` gives each one typed columns and relations, such as `Product::name`, `Product::price` and `Category::products`, which the resources below bind to with no other declaration. At this stage, the [Laravel for Rust policies](https://laravel.com/rust/docs/0.x/authorization) let every member of the team manage the catalog.

## The development catalog contains products

Copy Shop's catalog seeder, [`database/seeders/catalog.rs`](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/catalog.rs), to the same path in your application. Declare `mod catalog;` and `pub use catalog::catalog;` in the seeders' module, then call it after `team`:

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
The next command drops every table of Shop's development database and fills it again with the seed's records.
:::

```shell
laravel migrate:fresh --seed
```

The seed creates eight categories and eighteen products. Headphones and Speakers sit under Audio, and each product belongs to one of the categories.

## Products have a form and a searchable list

Write the products' resource:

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

The slug follows the name as the user types it, and its pattern accepts what that derivation writes, accented letters included. The category select needs a registered categories resource, which the next step adds before you start the panel. [Forms](../forms/index.md) and [Tables](../tables/index.md) cover the builders used here.

Once both resources are registered, open **Products** and choose **New product**. On a wide container, the form shows the details, the pricing and the media beside the status and the category; on a narrower one, the groups stack. Type a name to fill its slug, then submit without a price: the price shows its error, and no product is created.

## The sidebar opens the catalog

Write the categories' resource, which gives a product its category choices:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Derive, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Category, CategoryPolicy};

/// The catalog's shelves.
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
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
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            TextColumn::count(Category::products)
                .label("Products")
                .sortable(),
        ))
    }
}
# fn main() {}
```

Declare and export both resources in `src/admin/resources/mod.rs`: `mod categories;`, `mod products;`, `pub use categories::CategoryResource;` and `pub use products::ProductResource;`. Then add the sidebar's group and register the resources:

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

Reload `/admin` and open **Products** under **Catalog**. Search for `head`, sort by **Price** and filter the status to **Active**. Open a product's edit page, such as `/admin/products/aria-wireless-headphones/edit`, change its stock and press **Save changes**: a toast confirms the save.

Open **Categories** to see how many products each category holds. [Add categories, customers and orders](relations.md) gives this resource its parent select and its modal forms.

## What you built

- Category and product tables, with PostgreSQL's extension for accent-insensitive search.
- Models with typed columns, factories and a product status enum.
- A seeded catalog of eight categories and eighteen products.
- A product form whose slug follows its name, and a list that searches, sorts and filters by status and category.
- A **Catalog** group in the sidebar holding both resources.

## Next

[Decide who does what](roles.md)
