# Building the Catalog

Set up a store's admin panel and give it products, categories and two roles.

## Introduction

In this tutorial you build the admin panel of Shop, a small online store. Two people use it. Olivia runs the store and sets the prices. Sam packs the orders and looks things up.

![The product editor of Shop, with price, stock, photos and category.](../../art/product-light.webp)

### What you will build

The tutorial has four chapters, and each one ends with something you can use:

1. **The catalog**, on this page: products, categories and what each role may do.
2. [**Customers and orders**](customers-and-orders.md): a list the team works through, and a page for each order.
3. [**Actions and the dashboard**](actions-and-dashboard.md): a button that ships orders, and charts of the sales.
4. [**Testing and shipping**](testing-and-shipping.md): tests, health checks and a deployment.

If you only want to add one resource to a panel you already have, follow the [quickstart](../getting-started/quickstart.md) instead.

You may compare your code with the finished store at any time. [Try the example store](../getting-started/index.md#example-apps) explains how to run it.

## Setting up the shop

You need the [tools that Halogen requires](../getting-started/installation.md#requirements), the Laravel CLI, Node for the starter's frontend and an empty PostgreSQL database named `shop`.

Create the application and add Halogen. When the command asks for a language, choose Rust:

```sh tab="React" tab-group="renderer"
laravel new shop
cd shop
cargo add halogen halogen-react
```

```sh tab="Svelte" tab-group="renderer"
laravel new shop
cd shop
cargo add halogen halogen-svelte
```

```sh tab="Vue" tab-group="renderer"
laravel new shop
cd shop
cargo add halogen halogen-vue
```

Enable the `database-postgres` feature of `laravel-rust` in `Cargo.toml`. Then set the name and the connection in `.env`:

```ini
APP_NAME=Shop
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres@127.0.0.1/shop
```

### Adding a role to the user

Olivia and Sam may do different things, so each user needs a role. Replace the user model, and export `Role`, `User` and `UserFactory` from `src/models/mod.rs`:

```rs title="src/models/user.rs"
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// What a member of the shop's team does, which decides what the panel lets them do.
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
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Runs the shop: the catalog, the customers and every order.
    Admin,
    /// Packs and ships the orders and looks after the customers, and reads the
    /// catalog.
    Staff,
}

/// A member of the shop's team, who logs in to the panel with their email and
/// password.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub role: Role, // [!code ++]
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }
}

#[factory(User)]
pub struct UserFactory;

/// An admin, unless a state says otherwise.
impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: Role::Admin, // [!code ++]
        })
    }

    pub fn staff(self) -> Self {
        self.state(|user, _| user.role(Role::Staff))
    }
}
```

The table needs the column as well. Replace the migration that creates the users, and keep the others as they are:

```rs title="database/migrations/0001_01_01_000000_create_users_table.rs"
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            table.string("role");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
```

### Creating the panel

Register Halogen's commands inside `configure()`, and keep what the starter has there:

```rs title="src/app.rs"
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        // Keep the existing migrations, authentication, routing and middleware.
        .with_providers(|providers| {
            providers
                .add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
        })
}
```

Then run the installer:

```sh
laravel halogen:install
```

It writes the panel, a policy and a test, and registers the panel. Remove the provider you added above, because the panel brings the same commands.

Next, decide who may open the panel. Everyone in Shop's users table works for the store, so the rule lets every user in:

```rs title="src/policies/admin.rs"
use laravel::auth::policy;

use crate::models::User;

/// Who may enter the panel, beside what each resource's policy lets them do there.
pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    /// The whole team: every user is an admin or one of the staff.
    pub fn view_panel(_user: &User) -> bool {
        true
    }
}
```

:::warning
Shop keeps its customers in a table of their own. If your users table also holds customers, don't use this rule, because it would let them into the panel.
:::

### Creating the team

A seeder adds Olivia and Sam:

```rs title="database/seeders/team.rs"
use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Role, User};

/// The shop's team: an admin and one of the staff, who both log in with the password
/// `password`.
const TEAM: [(&str, &str, Role); 2] = [
    ("Olivia Martin", "admin@example.com", Role::Admin),
    ("Sam Rivera", "staff@example.com", Role::Staff),
];

#[seeder]
pub async fn team() -> laravel::Result<()> {
    for (name, email, role) in TEAM {
        create!(User {
            name,
            email,
            email_verified_at: laravel::now(),
            password: "password",
            role,
        })
        .await?;
    }

    Ok(())
}
```

Declare `mod team;` and `pub use team::team;` in the seeders module, and call the seeder:

```rs title="database/seeders/mod.rs"
use laravel::db::seeder;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    team().await?;

    Ok(())
}
```

Next, create the tables and fill them. You will do this a few times in this tutorial.

:::warning
`migrate:fresh` drops every table first. Make sure that `DATABASE_URL`, in `.env` and in your shell, points to a database that holds nothing you need.
:::

```sh
laravel migrate:fresh --seed
```

Both accounts have the password `password`, so never seed them in production.

### Adding the store's brand

Copy `logo.svg`, `logo-dark.svg` and `favicon.svg` from [Shop's public files](https://github.com/halogenhq/halogen/tree/main/examples/shop/public) into `public/`.

Next, give the panel a home page of its own. Write a dashboard with an empty slug, which puts it at `/admin` itself. It has no widgets until the third chapter:

```rs title="src/admin/dashboard.rs"
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::models::User;

/// The panel's home page: how the shop did over the last month.
pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
    }
}
```

Then replace the panel with this one. Keep the `pub mod resources;` line at the top of the file, and add `pub mod dashboard;` beside it:

```rs title="src/admin/mod.rs"
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

/// The shop's panel at `/admin`, where the team ships the orders and keeps the
/// catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        .dashboard::<dashboard::ShopDashboard>()
}
```

Start the application:

```sh
laravel dev
```

Open `/admin` and sign in as Olivia, with `admin@example.com` and `password`. You see Shop's logo and an empty dashboard.

## Products and categories

Each product belongs to a category, and a category may sit under another one.

### Creating the tables

Create three migrations. The timestamp in each filename keeps them in order, so the categories exist before the products that refer to them:

```sh
laravel make:migration create_unaccent_extension
laravel make:migration create_categories_table
laravel make:migration create_products_table
```

The first one lets a [search](../tables/searching.md) for "cafe" find "Café" on PostgreSQL. Your database user needs permission to install the extension:

```rs title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"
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
```

A category has a parent, which may be empty:

```rs title="database/migrations/0001_01_01_000004_create_categories_table.rs"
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
```

A product has a price, a stock count and a status:

```rs title="database/migrations/0001_01_01_000005_create_products_table.rs"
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
```

### Writing the models

The product's status is an enum with a label, a color and an icon for each case. The form uses all three, and the list uses the label and the color:

```rs title="src/models/product.rs"
use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::str::Str;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, User};

/// Whether the store sells a product. Its label and color are the same in the
/// form's buttons and the list's badges, and the buttons add its icon.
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

/// Every member of the team keeps the catalog, until the end of the chapter narrows it.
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
```

The product uses its slug in addresses, as in `/admin/products/aria-headphones/edit`. The category goes in a file of its own:

```rs title="src/models/category.rs"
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

/// Every member of the team keeps the catalog, until the end of the chapter narrows it.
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
```

Each file also holds a policy and a factory. The policies allow everything until the end of this chapter, where you change them.

Declare `mod product;` and `mod category;` in `src/models/mod.rs`. Export both models with their policies and factories, and `ProductStatus`.

### Filling the catalog

Copy [catalog.rs](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/catalog.rs) to `database/seeders/`. It holds eight categories and eighteen products. Add `mod catalog;` and `pub use catalog::catalog;` to the seeders module, and call it after the team:

```rs title="database/seeders/mod.rs"
use laravel::db::seeder;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    team().await?;
    catalog().await?; // [!code ++]

    Ok(())
}
```

Then create everything again. This deletes what you added by hand:

```sh
laravel migrate:fresh --seed
```

### Creating the product resource

Most of this file is the form. A wide column holds the details, the price and the photos, and a narrow one holds the status and the category. On a small screen, the narrow column goes below the wide one:

```rs title="src/admin/resources/products.rs" preview="A product form with sections for the details, the price, the photos, the status and the category."
use halogen::Icon;
use halogen::form::{
    ContainerSize, Derive, FileUpload, Flex, Form, Group, Money, RichEditor,
    RichEditorTool, Section, Select, TextInput, Toggle, ToggleButtons,
};
use halogen::table::{SelectFilter, Table, TextColumn};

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
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        use RichEditorTool::*;

        form.components([Flex::new().from(ContainerSize::Xl3).schema((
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
                Section::new("Media").schema([FileUpload::new(Product::images)
                    .hidden_label()
                    .image()
                    .disk("public")
                    .directory("products")
                    .reorderable()
                    .max_files(8)]),
            )),
            Group::new().without_grow().schema((
                Section::new("Status").schema((
                    ToggleButtons::new(Product::status)
                        .enum_options()
                        .enum_colors()
                        .enum_icons()
                        .default(ProductStatus::Draft)
                        .grouped()
                        .hidden_label(),
                    Toggle::new(Product::featured)
                        .helper_text("Shown on the store's home page."),
                )),
                Section::new("Organization").schema([Select::tree(
                    Product::category_id,
                    Category::name,
                    Category::parent_id,
                )
                .label("Category")
                .required()]),
            )),
        ))])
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
                    .enum_labels()
                    .enum_colors()
                    .sortable(),
            ))
            .filters((
                SelectFilter::new(Product::status).enum_options(),
                SelectFilter::relationship(Product::category, Category::name)
                    .label("Category"),
            ))
    }
}
```

These parts of the file may be unfamiliar:

- The status tells its own label, color and icon. `enum_options`, `enum_colors` and `enum_icons` read them. The [enums page](../resources/enums.md) says what else reads them.
- `derive_from` writes the slug while Olivia types the name, until she changes the slug herself.
- The [file upload](../forms/file-upload.md) takes up to eight photos, which she may drag into order. They are stored on the `public` disk.
- The [tree select](../forms/relationship-select.md#tree-selects) shows the categories under their parents.
- A product starts as a draft, until Olivia changes its status.
- The two [filters](../tables/filters.md) narrow the list to a status or a category.

### Creating the category resource

A category has three fields, so it doesn't need pages of its own. Use `simple` to open the create and edit forms in a [modal](../resources/listing-records.md#simple-resources) over the list:

```rs title="src/admin/resources/categories.rs" preview="A category list with parents and product counts, and the open row menu for Headphones."
use halogen::Icon;
use halogen::form::{Derive, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Category, CategoryPolicy};

/// The catalog's shelves, in a tree. A category is a few fields, so the list creates
/// and edits them in its modal, with no page of their own.
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple,
    navigation_icon = Icon::FolderTree,
    navigation_group = Department::Catalog,
    navigation_sort = 2,
    record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .required()
                .max_length(255)
                .unique(),
            Select::tree(Category::parent_id, Category::name, Category::parent_id)
                .label("Parent")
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
```

A category can't be its own parent. The `ignore_record` method leaves it out of the list of parents, along with everything under it.

### Adding both to the panel

Declare `mod products;` and `mod categories;` in `src/admin/resources/mod.rs`, and export both resources. Then register them in the panel, under a group in the sidebar:

```rs title="src/admin/mod.rs"
use halogen::{Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the
/// catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        // [!code ++:3]
        .navigation_groups([
            NavigationGroup::new(Department::Catalog).icon(Icon::Store)
        ])
        .dashboard::<dashboard::ShopDashboard>()
        .resource::<resources::ProductResource>() // [!code ++]
        .resource::<resources::CategoryResource>() // [!code ++]
}
```

Try it out:

1. Open **Products** and search for "Aria".
2. Edit the product, change its price and save.
3. Filter the list by status, and sort it by price.
4. Open **Categories**, edit **Audio** and look at **Parent**. Audio isn't offered, and neither is Headphones, which sits under it.

## Giving each role its permissions

So far, Sam can change a price. Only Olivia should do that, so the staff may read the catalog but not change it.

In the category's file, replace only `CategoryPolicy`, and add `Access` to the import from `laravel::auth`:

```rs title="src/models/category.rs"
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
pub fn keeps_catalog(user: &User) -> Access {
    if user.is_admin() {
        Access::allow()
    } else {
        Access::deny("Only an admin changes the catalog.")
    }
}
```

Export `keeps_catalog` from `src/models/mod.rs`, and import it in the product's file from `crate::models`. Then replace `ProductPolicy` there in the same way:

```rs title="src/models/product.rs"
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
}
```

Sign in as Sam, with `staff@example.com` and `password`. He can search and read both lists, and the buttons to create, edit and delete are gone.

Then let him open `/admin/products/create` directly. The answer is `403`, because the [policy](../users/policies.md) checks every request and not only the buttons.

## Next steps

The store has something to sell. Next, give it [customers and orders](customers-and-orders.md).
