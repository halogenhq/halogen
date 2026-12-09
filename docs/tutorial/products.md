---
title: Manage products
description: Give Shop's catalog its tables and models, seed eighteen products, and build the products' list and form with a resource.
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

Give Shop its products and categories, with eighteen products seeded across eight shelves. Build the pages to search, filter, create and edit them. At the end, the sidebar holds a Catalog group with Products and Categories.

![A product's edit page: Details, Pricing & inventory and Media sections in a wide column, beside Status and Organization in an aside](../../art/product-light.webp)

## Before you start

You finished [Set up the shop](set-up.md): the team logs in at `/admin` and sees an empty dashboard.

## The catalog has its tables

A category is a shelf of the catalog, which may sit under another: Headphones and Speakers under Audio. A product sits on one shelf. Create the two tables' migrations, categories first, since products refer to them:

```shell
laravel make:migration create_categories_table
laravel make:migration create_products_table
```

`make:migration` names each file by the time you run it; Shop's files carry the names in the titles below. Fill them in:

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

On PostgreSQL, the panel's searches ignore accents through the `unaccent` extension. Create a third migration with `laravel make:migration create_unaccent_extension` and fill it in below. MySQL and MariaDB use accent-insensitive collations without an extension. SQLite's default search ignores ASCII case but keeps accents; the migration does nothing there.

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

## Products and categories are models

Each model lives in a file of its own with its policy and its factory. A product's status is an enum, whose label, color and icon the panel shows wherever the status appears:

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

halogen::columns!(Product);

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

`halogen::columns!(Product)` binds the model's typed columns, such as `Product::name`, to Halogen's builders. Every model whose columns appear in builders calls it once. `#[default]` marks the columns whose table gives them a value, so a create may leave them out.

The category points at its parent and lists its products:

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

halogen::columns!(Category);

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

Declare both in `src/models/mod.rs`, with `mod category;` and `mod product;`, and export them: `pub use category::{Category, CategoryFactory, CategoryPolicy};` and `pub use product::{Product, ProductFactory, ProductPolicy, ProductStatus};`. A policy is a plain [Laravel for Rust policy](https://laravel.com/rust/docs/0.x/authorization.md); [Decide who does what](roles.md) gives these two their rules.

## The catalog is seeded

Shop's catalog is the same on every machine: eight categories two levels deep and eighteen products, written out as constants. Copy [`database/seeders/catalog.rs`](https://github.com/halogenhq/halogen/blob/main/examples/shop/database/seeders/catalog.rs) from Shop into your app, declare it in `database/seeders/mod.rs` with `mod catalog;` and `pub use catalog::catalog;`, and call it after the team:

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

Rebuild the development database:

:::warning
`migrate:fresh` drops every table before running the migrations and seeders. Use Shop's development database; any records you added there are deleted.
:::

```shell
laravel migrate:fresh --seed
```

The seed prints `team`, `catalog` and `database` with their times.

## Products have a list and a form

A resource gives a model its pages in the panel: a list, a create page, an edit page and a View page. `#[halogen::resource]` turns an `impl` block into one, from the model, its policy and two functions: `form`, the fields of the create and edit pages, and `table`, the list's columns and filters. Write the products':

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
                        .regex("^[a-z0-9]+(?:-[a-z0-9]+)*$")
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

Each field and column takes a model column, such as `Product::price`, and each builder accepts only the columns it can show: a `Toggle` on `Product::name` doesn't compile. Every field writes its column through the model's setter once its rules pass, and `unique()` checks the products' table. The form's layout puts the details, the pricing and the photos in a wide column, and the status and the category in an aside beside it, which moves under the wide column when the form is narrower than `ContainerSize::Xl3`. `Select::tree` shows the categories as the tree they form, Headphones under Audio. [Forms](../forms/index.md) and [Tables](../tables/index.md) describe each builder.

## Categories have a list

The product's category select reads through the categories' own resource, which decides what a user may pick, so the categories need a resource too. A plain one serves until [Add categories, customers and orders](relations.md) gives it the tree:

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

Export both from `src/admin/resources/mod.rs`, with `mod categories;`, `mod products;`, `pub use categories::CategoryResource;` and `pub use products::ProductResource;`. Then add them to the panel, with a Catalog group in the sidebar that they join by value:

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

Reload `/admin`. The sidebar has a Catalog group with Products and Categories:

- **Products** lists the eighteen products, ten to a page, with each SKU under its name. Type `head` in the search and the list keeps the headphones; click **Price** to sort by it; open **Filters** and pick **Active** to hide the drafts and the archived products.
- **New product** opens the form. Type a name and the slug follows it. Leave the price empty and press **Create**: the price field shows its error, and nothing is written.
- A row opens its product's edit page, at the product's slug, such as `/admin/products/aria-wireless-headphones/edit`. Change the stock and press **Save changes**; the panel saves and confirms it in a toast.

The panel checks the resources as it boots. A form that could leave out a column the table requires, such as `category_id`, stops the app with a message that names the resource and the column, so the mistake never reaches a user as a failed `INSERT`.

## What you built

- The catalog's tables, with an extension for accent-free search on PostgreSQL.
- `Product` and `Category` models with typed columns, a status enum, policies and factories.
- A seed of eight categories and eighteen products.
- A products resource with a searchable, sortable, filterable list and a form in sections, and a first categories resource.
- A Catalog group in the sidebar.

## Next

Every member of the team can still change the catalog. [Decide who does what](roles.md) keeps it the admins'.
