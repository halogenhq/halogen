---
title: Build your first resource
description: Build a Products resource with typed fields, a searchable table, a policy and focused request tests.
type: tutorial
related:
  - getting-started/installation
  - tutorial
  - resources/create-a-resource
  - testing/smoke-tests
prerequisites:
  - getting-started/installation
---

Build a Products resource with a validated form and a searchable list in about 15 minutes. The deletion rule keeps products with remaining stock in the catalog.

![Shop's product form with details, pricing, inventory and category fields.](../../../art/product-light.webp)

## Before you start

Finish [Install Halogen](installation.md) and verify that you can sign in at `/admin`. This focused resource uses fewer fields than the complete Shop form shown above.

## Products have a database table

Generate and fill the migration:

```shell
laravel make:migration create_products_table
```

```rust,standalone_crate {title="database/migrations/2026_12_10_090000_create_products_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name");
            table.string("sku").length(32).unique();
            table.decimal("price", 10, 2);
            table.integer("stock").default(0);
            table.timestamps();
        })
        .await
}
# fn main() {}
```

```shell
laravel migrate
```


The table stores a unique SKU and defaults stock to zero. Its decimal price remains a decimal value in the model.

## The model owns its deletion rule

Create the model, policy and factory:

```rust,standalone_crate {title="src/models/product.rs"}
# use app::*;
use laravel::auth::{Access, policy};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::User;

/// Something the shop sells.
#[model]
pub struct Product {
    pub id: i64,
    pub name: String,
    /// The stock-keeping unit that the warehouse labels the product with.
    pub sku: String,
    pub price: Decimal,
    /// The units on the shelf.
    #[default]
    pub stock: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Everyone in the panel keeps the catalog, and a product leaves it once it's sold out.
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

    pub fn delete(_user: &User, product: &Product) -> Access {
        match product.stock {
            0 => Access::allow(),
            _ => Access::deny("Sell out a product before you delete it."),
        }
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: fake.words(3),
            sku: format!("SKU-{}", fake.unique().alphanumeric(6).to_uppercase()),
            price: fake.decimal(5..=500, 2),
        })
    }
}
# fn main() {}
```


Declare the module in `src/models/mod.rs` and export `Product`, `ProductFactory` and `ProductPolicy`. Run `cargo check` to catch a missing export or incompatible declaration. The policy returns a reason when stock prevents deletion.

## The panel has a form and searchable list

Generate the resource:

```shell
laravel make:halogen-resource Product --generate
```


The generator writes the resource, its registration and focused tests. Replace the generated form and table with this complete declaration, including the explicit decimal input:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    navigation_icon = Icon::Package,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::sku)
                .label("SKU")
                .required()
                .max_length(32)
                .unique(),
            TextInput::new(Product::price)
                .prefix("$")
                .required()
                .min_value(0.0), // [!code ++]
            TextInput::new(Product::stock).min_value(0).suffix("units"),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name)
                .description(Product::sku)
                .sortable()
                .searchable(),
            TextColumn::new(Product::price).money("USD").sortable(), // [!code ++]
            TextColumn::new(Product::stock).numeric(0).sortable(),
        ))
    }
}
# fn main() {}
```


Open **Products**. The list displays names, USD prices and stock. The name column is searchable and the headings offer sorting. [`TextInput`](../forms/text-input.md) supplies the numeric constraint; [`TextColumn`](../tables/text-column.md) supplies display formatting.

## Invalid and denied operations are visible

Create a product with stock `5`, then try the same SKU on another product. The server rejects the duplicate. Leave price empty to check required validation, then submit a nonnegative price and save.

The product with remaining stock cannot be deleted. Change its stock to `0` and save; the policy permits deletion. Search for part of its name and sort by price to check the table declarations too.

These outcomes come from validation and policy checks on the server. [Policies and record scopes](../concepts/authorization.md) explains why changing a browser control doesn't bypass them.

## Request checks and schema snapshots cover the resource

Use the generated test file:

```rust,no_run,test_harness {title="tests/products_resource.rs"}
//! `ProductResource` lists, creates, edits and deletes products, and keeps what a user
//! sees of its form and table in `tests/snapshots/products.user.json`.

use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn products_pass_the_smoke_test(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    // The users whom the policy denies, such as `[&viewer]`, once it denies anyone.
    assert_resource_smoke::<ProductResource>(&app, &user, [], async || {
        Product::factory().create().await
    })
    .await
}

#[laravel::test]
async fn products_keep_their_schema(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    assert_schema_snapshot::<ProductResource>(&user, "user").await
}
```


The factory's zero stock allows the smoke user's deletion step. The smoke helper compares requests with policy answers; the snapshot records the visible schema. Run:

```shell
cargo test --test products_resource
```


A missing snapshot is written for review and fails its assertion. Read it before accepting the file, then rerun the command. Commit the reviewed snapshot with the declaration. See [smoke tests](../testing/smoke-tests.md) for coverage and limitations.

## What you built

- A product table and typed model.
- A stock-dependent deletion policy.
- A validated form and searchable, sortable list.
- A smoke test and reviewable schema snapshot.

## Next

[Build the Shop](../tutorial/index.md)
